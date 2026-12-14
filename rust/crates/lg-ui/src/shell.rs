//! The window around the views (Java: `TomatoGUI.create`): the menu bar, the row of main tabs (`TabBar`), the
//! status bar (`StatusBar`). Painted as Java paints them, at the same sizes.

use crate::jtext;
use crate::theme::{self, Palette, fixed, s};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

/// The main tabs in the order the app opens with (Java: `restoreOrder`'s default).
pub const TABS: [&str; 9] = ["Profile", "Inventory", "Characters", "Game Modes", "Battles", "Social", "Guild", "Server", "Settings"];

/// Height of the menu bar, the tab row (without its bottom line) and the status bar.
const MENU_H: f32 = 44.0; // as tall as Java's FlatLaf title bar
const TAB_H: f32 = 46.0;
/// The focus line under the tabs.
const FOCUS_LINE: f32 = 4.0;
/// The focus boxes standing on it: the others, and the one picked (taller, wider, above them).
const BOX_H: f32 = 34.0;
const BOX_ON_H: f32 = 44.0;
const STATUS_H: f32 = 43.0;
/// The account icon's place at the left of the tab row (the tabs start after it).
pub const ACCOUNT_W: f32 = 58.0;

/// How the update button looks: gold; dark while busy; glowing with a sliding shine when an update is there; a
/// progress bar while downloading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateLook {
    Normal,
    Busy,
    Available,
    Downloading,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Server {
    NotConfigured,
    Offline,
    Connected,
}

/// What the frame shows and what was clicked in it.
#[derive(Debug, Clone)]
pub struct Shell {
    pub order: Vec<String>,
    pub selected: String,
    pub sniffing: bool,
    /// Whose records the sniffer keeps, when not the usual: the testing game (none), another player (theirs).
    pub playing: Option<(String, String)>,
    pub server: Server,
    /// The server label's tooltip.
    pub server_tip: String,
    /// The bell: its entries (title, line), whether something is new, whether its list is open; clicks this frame.
    pub notifications: Vec<(String, String)>,
    pub unread: bool,
    pub bell_open: bool,
    pub clicked_bell: bool,
    pub clicked_notification: Option<usize>,
    /// The Info menu: open, and the item picked this frame.
    pub info_open: bool,
    pub clicked_info: Option<&'static str>,
    /// Info > Newcomer's Guide's own menu (Quick tour, Extensive tour) is open.
    pub guide_menu_open: bool,
    /// Where the menus end in the menu bar (the dungeon you are in shows after them), and the bar.
    pub menu_end: f32,
    pub menu_rect: Rect,
    /// E.g. "rust stable v0.0.2" for a release (Java: "stable" for a released app), "rust build v0.0.2" built here.
    pub version: String,
    pub overlays_on: bool,
    /// Clicks this frame.
    pub clicked_sniffer: bool,
    pub clicked_overlay: bool,
    pub clicked_updates: bool,
    pub clicked_server: bool,
    /// The update button (Java `UpdateButton`): what it says, its tooltip, how it looks, the download's progress.
    pub update_text: String,
    pub update_tip: String,
    pub update_look: UpdateLook,
    pub update_progress: f32,
    /// Tabs being reordered (Java `TabBar`): each tab's x as drawn (gliding to its slot), the tab dragged (its
    /// title, where it was grabbed, its x), when the last frame was, and whether a drag ended this frame.
    pub tab_x: std::collections::HashMap<String, f32>,
    pub dragged: Option<(String, f32, f32)>,
    pub tab_time: f64,
    pub order_changed: bool,
    /// The focus (see `focus.rs`): the runs that can be one, the one picked, and what was clicked this frame
    /// (`Some(None)`: the one on clicked again, leaving the focus).
    pub focus_boxes: Vec<FocusBox>,
    pub focus_on: Option<i32>,
    pub clicked_focus: Option<Option<i32>>,
    /// A focus box being dragged to another place: its id and where it was grabbed (from its left edge).
    focus_drag: Option<(i32, f32)>,
    /// The boxes' order during a drag (their ids), as the swaps so far have made it.
    focus_drag_seq: Option<Vec<i32>>,
    /// While a box is dragged (and until all are in place after): each box's left as drawn, gliding to its place,
    /// and when the last frame was.
    focus_glide: Option<(std::collections::HashMap<i32, f32>, f64)>,
    /// The boxes' new order after a drag ended (their ids), this frame.
    pub focus_order: Option<Vec<i32>>,
    /// A box taken out of the row this frame (dropped on the cross, or its own cross clicked).
    pub deleted_focus: Option<i32>,
    /// The cross was clicked: every box shows its own cross to take it out, until the cross is clicked again.
    focus_deleting: bool,
    /// When each box first stood in the row (the ones there from the start: never), for a new one popping up.
    focus_seen: Option<std::collections::HashMap<i32, f64>>,
    /// The account icon left of the tabs: the character shown's look, whether its bar is open, a click this frame.
    pub account_icon: Option<egui::TextureId>,
    pub account_open: bool,
    pub clicked_account: bool,
    /// The bubble popping as the bar opens (when it was clicked; the bar asked for once it pops), and blowing up
    /// again once it closed (when).
    pop_at: Option<f64>,
    inflate_at: Option<f64>,
    was_open: bool,
    /// Pictures (ui-shot): the pop held at this many seconds after the click (the bar never asked for).
    pub pop_preview: Option<f32>,
}

/// One focus in the row under the line: a run's character.
#[derive(Debug, Clone)]
pub struct FocusBox {
    pub id: i32,
    pub title: String,
    pub sub: String,
    pub icon: Option<egui::TextureId>,
}

impl Default for Shell {
    fn default() -> Self {
        Shell {
            order: TABS.iter().map(|t| t.to_string()).collect(),
            selected: TABS[0].into(),
            sniffing: false,
            playing: None,
            server: Server::Offline,
            server_tip: String::new(),
            notifications: Vec::new(),
            unread: false,
            bell_open: false,
            clicked_bell: false,
            clicked_notification: None,
            info_open: false,
            clicked_info: None,
            guide_menu_open: false,
            menu_end: 0.0,
            menu_rect: Rect::NOTHING,
            // a release (built by the release workflow) says "stable", any other build "build"
            version: format!("rust {} v{}", if option_env!("LG_STABLE").is_some() { "stable" } else { "build" }, env!("CARGO_PKG_VERSION")),
            overlays_on: false,
            clicked_sniffer: false,
            clicked_overlay: false,
            clicked_updates: false,
            clicked_server: false,
            update_text: "CHECK UPDATES".into(),
            update_tip: String::new(),
            update_look: UpdateLook::Normal,
            update_progress: 0.0,
            tab_x: Default::default(),
            dragged: None,
            tab_time: 0.0,
            order_changed: false,
            focus_boxes: Vec::new(),
            focus_on: None,
            clicked_focus: None,
            focus_drag: None,
            focus_drag_seq: None,
            focus_glide: None,
            focus_order: None,
            deleted_focus: None,
            focus_deleting: false,
            focus_seen: None,
            account_icon: None,
            account_open: false,
            clicked_account: false,
            pop_at: None,
            inflate_at: None,
            was_open: false,
            pop_preview: None,
        }
    }
}

fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    jtext::width(ui.painter(), text, font)
}

fn text(ui: &Ui, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32) -> Rect {
    jtext::draw(ui.painter(), pos, align, text, &font, color)
}

impl Shell {
    /// The frame in the whole of `ui`; `view` fills the content area with the selected tab.
    pub fn show(&mut self, ui: &mut Ui, p: &Palette, view: impl FnOnce(&mut Ui, &str)) {
        self.clicked_sniffer = false;
        self.clicked_overlay = false;
        self.clicked_updates = false;
        self.clicked_server = false;
        self.clicked_bell = false;
        self.clicked_notification = None;
        self.clicked_info = None;
        self.clicked_focus = None;
        self.focus_order = None;
        self.clicked_account = false;
        let all = ui.max_rect();
        let painter = ui.painter().clone();
        painter.rect_filled(all, 0.0, p.sand);

        // the title bar with the menus in it (FlatLaf's: icon, menus, the title in the middle, the window's buttons);
        // dragged it moves the window, a double click maximizes it
        let menu = Rect::from_min_size(all.min, vec2(all.width(), MENU_H));
        // the tab row's colour and no line under it: Java's title bar runs straight into the tabs
        painter.rect_filled(menu, 0.0, p.sand);
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let bar = ui.interact(menu, ui.scope_id().with("title-bar"), Sense::click_and_drag());
        // the title bar is clickable (double click) but drags the window: no hand over it
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(crate::widgets::NO_HAND), bar.id));
        // the system moves it from the press on (as the overlays): waiting for the drag to start missed it on a window
        // just opened or not active; the system then keeps the release, so a double click is counted from the presses
        let pressed = bar.hovered() && ui.input(|i| i.pointer.primary_pressed());
        let mut double = false;
        if pressed {
            let now = ui.input(|i| i.time);
            let last_id = egui::Id::unique("lg-title-last-press");
            let last = ui.ctx().data(|d| d.get_temp::<f64>(last_id));
            double |= last.is_some_and(|t| now - t < 0.4);
            ui.ctx().data_mut(|d| d.insert_temp(last_id, if double { f64::MIN } else { now }));
            if !double {
                // a window opened behind another (its own process's active one, but not the system's) doesn't move:
                // the press makes it the system's first, as a click lets it
                bring_forward();
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        }
        if double {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        let icon = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(egui::Id::unique("lg-title-icon"))).unwrap_or_else(|| {
            let img = image::load_from_memory(include_bytes!("../../../assets/icon/lootgobbler-32.png"))
                .map(|i| i.to_rgba8())
                .unwrap_or_default();
            let t = ui.ctx().load_texture(
                "title-icon",
                egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()),
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("lg-title-icon"), t.clone()));
            t
        });
        painter.image(
            icon.id(),
            Rect::from_center_size(pos2(menu.left() + 8.0 + 11.0, menu.center().y), vec2(22.0, 22.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let title_font = theme::head(22.0);
        let title_w = jtext::width(&painter, "Loot Gobbler", &title_font);
        let title_r = Rect::from_center_size(menu.center(), vec2(title_w + 16.0, menu.height() - 8.0));
        let icon_r = Rect::from_center_size(pos2(menu.left() + 8.0 + 11.0, menu.center().y), vec2(30.0, 30.0));
        // the goblin and the name open About, as Info > About does
        let about_icon = ui.interact(icon_r, ui.scope_id().with("title-icon-about"), Sense::click()).on_hover_text("About Loot Gobbler");
        let about_title = ui.interact(title_r, ui.scope_id().with("title-about"), Sense::click()).on_hover_text("About Loot Gobbler");
        if about_icon.hovered() || about_title.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if about_icon.clicked() || about_title.clicked() {
            self.clicked_info = Some("About");
        }
        let title_ink = if about_title.hovered() { p.gold } else { mix(p.title_fg, p.gold, 0.5) };
        jtext::draw(&painter, menu.center(), Align2::CENTER_CENTER, "Loot Gobbler", &title_font, title_ink);
        // minimize, maximize / restore, close
        let mut bx = menu.right();
        for which in [2, 1, 0] {
            // as wide as Java's (FlatLaf's) window buttons
            let r = Rect::from_min_max(pos2(bx - 66.0, menu.top()), pos2(bx, menu.bottom()));
            bx -= 66.0;
            let resp = ui.interact(r, ui.scope_id().with(("window-button", which)), Sense::click());
            if resp.hovered() {
                let bg = if which == 2 { Color32::from_rgb(0xC4, 0x2B, 0x1C) } else { p.title_fg.gamma_multiply(0.15) };
                painter.rect_filled(r, 0.0, bg);
            }
            let ink = if resp.hovered() && which == 2 { Color32::WHITE } else { p.title_fg };
            let c = r.center();
            let st = Stroke::new(1.0, ink);
            match which {
                0 => {
                    painter.line_segment([pos2(c.x - 8.0, c.y), pos2(c.x + 8.0, c.y)], st);
                }
                1 if maximized => {
                    painter.rect_stroke(Rect::from_min_size(pos2(c.x - 8.0, c.y - 4.0), vec2(12.0, 12.0)), 0.0, st, StrokeKind::Middle);
                    painter.line_segment([pos2(c.x - 4.0, c.y - 8.0), pos2(c.x + 8.0, c.y - 8.0)], st);
                    painter.line_segment([pos2(c.x + 8.0, c.y - 8.0), pos2(c.x + 8.0, c.y + 4.0)], st);
                }
                1 => {
                    painter.rect_stroke(Rect::from_center_size(c, vec2(16.0, 16.0)), 0.0, st, StrokeKind::Middle);
                }
                _ => {
                    painter.line_segment([pos2(c.x - 8.0, c.y - 8.0), pos2(c.x + 8.0, c.y + 8.0)], st);
                    painter.line_segment([pos2(c.x - 8.0, c.y + 8.0), pos2(c.x + 8.0, c.y - 8.0)], st);
                }
            }
            if resp.clicked() {
                ui.ctx().send_viewport_cmd(match which {
                    0 => egui::ViewportCommand::Minimized(true),
                    1 => egui::ViewportCommand::Maximized(!maximized),
                    _ => egui::ViewportCommand::Close,
                });
            }
        }
        // the Info menu's button (Java's JMenu): gold while its menu is open, lighter while the pointer is on it
        let info_font = theme::body(20.0);
        let info_x = menu.left() + 8.0 + 22.0 + 6.0;
        let info_zone = Rect::from_min_max(
            pos2(info_x, menu.top()),
            pos2(info_x + 10.0 + jtext::width(&painter, "Info", &info_font) + 10.0, menu.bottom()),
        );
        let info_hover = ui.rect_contains_pointer(info_zone);
        if self.info_open {
            painter.rect_filled(info_zone, 0.0, p.gold_dark);
        } else if info_hover {
            painter.rect_filled(info_zone, 0.0, p.title_fg.gamma_multiply(0.15));
        }
        text(ui, pos2(info_x + 10.0, menu.center().y - 0.75), Align2::LEFT_CENTER, "Info", info_font, p.title_fg);
        self.menu_rect = menu;
        self.menu_end = info_zone.right();
        crate::guide::mark(ui, "menu.info", info_zone);
        if ui.interact(info_zone, ui.scope_id().with("info-menu"), Sense::click()).clicked() {
            self.info_open = !self.info_open;
            self.guide_menu_open = false;
        }
        if !self.info_open {
            self.guide_menu_open = false;
        }
        if self.info_open {
            // Java's Info menu: Logs, Release Notes, What's New Tour | Newcomer's Guide | About, Net traffic (no Java)
            const ITEMS: [(&str, bool); 8] = [
                ("Logs", true),
                ("Release Notes", true),
                ("What's New Tour", true),
                ("-", false),
                ("Newcomer's Guide", true),
                ("-", false),
                ("About", true),
                ("Net traffic", true),
            ];
            let mut guide_item = Rect::NOTHING;
            let mut guide_hovered = false;
            let mut others_hovered = false;
            // right under the Info button, at once (no fade-in), like Java's popup menu
            let area = egui::Area::new(egui::Id::unique("info-popup"))
                .order(egui::Order::Foreground)
                .fade_in(false)
                .fixed_pos(pos2(info_zone.left(), menu.bottom()))
                .show(ui.ctx(), |ui| {
                    menu_frame(p).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        for (label, on) in ITEMS {
                            if label == "-" {
                                menu_separator(ui, p, MENU_W);
                                continue;
                            }
                            let sub = label == "Newcomer's Guide";
                            let lit = sub && self.guide_menu_open;
                            let resp = menu_row(ui, p, MENU_W, label, on, sub, lit);
                            let resp = if on { resp } else { resp.on_hover_text("Not in the Rust app yet") };
                            if sub {
                                // a menu of its own: it opens as the pointer comes on it
                                guide_item = resp.rect;
                                guide_hovered = resp.hovered() || resp.clicked();
                            } else if resp.hovered() {
                                others_hovered = true;
                            }
                            if on && resp.clicked() && !sub {
                                self.clicked_info = Some(label);
                            }
                        }
                    });
                });
            if guide_hovered {
                self.guide_menu_open = true;
            } else if others_hovered {
                self.guide_menu_open = false;
            }
            crate::guide::mark(ui, "menu.info.popup", area.response.rect);
            let mut sub = Rect::NOTHING;
            if self.guide_menu_open {
                let a = egui::Area::new(egui::Id::unique("guide-popup"))
                    .order(egui::Order::Foreground)
                    .fade_in(false)
                    .fixed_pos(pos2(area.response.rect.right() - 2.0, guide_item.top() - MENU_PAD))
                    .show(ui.ctx(), |ui| {
                        menu_frame(p).show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            if menu_row(ui, p, 180.0, "Quick tour", true, false, false).clicked() {
                                self.clicked_info = Some("Quick tour");
                            }
                            menu_row(ui, p, 180.0, "Extensive tour", false, false, false).on_hover_text("Coming soon");
                        });
                    });
                sub = a.response.rect;
                crate::guide::mark(ui, "menu.guide.popup", sub);
            }
            let on_menus = ui.input(|i| i.pointer.interact_pos()).is_some_and(|q| info_zone.contains(q) || sub.contains(q));
            if self.clicked_info.is_some() || (area.response.clicked_elsewhere() && !on_menus) {
                self.info_open = false;
                self.guide_menu_open = false;
            }
        }

        // the tab row: drag a tab to reorder them; the others glide out of its way (Java `TabBar`)
        self.order_changed = false;
        // the tabs right under the title bar; under them the focus line: full gold while a focus is on, dimmed without
        // the account icon first (its bar opens over the tabs), the tabs after it
        let slot = Rect::from_min_size(pos2(all.left(), menu.bottom()), vec2(ACCOUNT_W, TAB_H));
        let row = Rect::from_min_size(pos2(all.left() + ACCOUNT_W, menu.bottom()), vec2(all.width() - ACCOUNT_W, TAB_H));
        let line = Rect::from_min_size(pos2(all.left(), row.bottom()), vec2(all.width(), FOCUS_LINE));
        painter.rect_filled(slot.union(row), 0.0, p.sand);
        let acc = ui
            .interact(slot, ui.scope_id().with("account-icon"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Your account: the character shown, the loot shown, your accounts, the settings");
        // hovered (or its bar open): a round mist swelling out from behind the frame, not a lit square
        let lit = ui.ctx().animate_bool_with_time(ui.scope_id().with("account-lit"), acc.hovered() || self.account_open, 0.18);
        // the character in a round gold frame filling the slot's height, standing on the line (which runs on under it
        // as under the tabs)
        let c = pos2(slot.center().x, slot.bottom() - 23.0);
        // all of it kept in the slot (a hair of the frame showed above it, over the account bar)
        let icon_painter = painter.with_clip_rect(slot.intersect(painter.clip_rect()));
        if lit > 0.0 {
            let t = lit * lit * (3.0 - 2.0 * lit);
            crate::widgets::golden_mist_faded(&icon_painter, c, 11.0 + 4.0 * t, t);
        }
        // opening: the bubble is dented from the left, pops (gold drops fly off, the character fades) and the bar
        // slides in; closed again, it blows up anew
        let now = ui.input(|i| i.time);
        if acc.clicked() {
            // the bar opens at once; its edge presses the bubble until it pops
            self.clicked_account = true;
            if !self.account_open && self.pop_at.is_none() {
                self.pop_at = Some(now);
            }
        }
        if self.was_open && !self.account_open {
            self.inflate_at = Some(now + f64::from(crate::account::SLIDE_S) * 0.6);
        }
        self.was_open = self.account_open;
        // hovered: the wreath's leaves coloured from the bottom up, done as the mist reaches its size, red through orange to yellow
        let fire = ui.ctx().animate_bool_with_time(ui.scope_id().with("account-laurel"), acc.hovered(), 0.18);
        if fire > 0.0 && fire < 1.0 {
            ui.ctx().request_repaint();
        }
        let ring = (if acc.hovered() { p.gold_hover } else { p.gold }, fire);
        let mut moving = false;
        if let Some(held) = self.pop_preview {
            self.pop_at = Some(now - f64::from(held));
        }
        if let Some(t0) = self.pop_at {
            let e = (now - t0) as f32;
            // over the bar sliding in (its edge is what presses; the drops fly over it)
            let above = ui
                .ctx()
                .layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("account-pop")))
                .with_clip_rect(Rect::from_min_max(slot.min, pos2(slot.right() + 40.0, slot.bottom())));
            if e < crate::account::PRESS_S {
                // dented as far as the bar's edge reached into it
                let edge = all.left() + crate::account::press_edge(e);
                let dent = (edge - (c.x - 21.5)).clamp(0.0, 16.0);
                bubble(&above, self.account_icon, c, 1.0, dent, 1.0 + 0.1 * dent / 16.0, 1.0, Some(ring));
            } else if e < crate::account::PRESS_S + POP_BURST {
                popped(&icon_painter, &above, self.account_icon, c, (e - crate::account::PRESS_S) / POP_BURST);
            } else {
                self.pop_at = None;
            }
            moving = true;
        } else if self.account_open {
            // under the bar: nothing (it blows up again once the bar is gone)
        } else if let Some(t0) = self.inflate_at {
            let u = ((now - t0) as f32 / INFLATE).clamp(0.0, 1.0);
            // out past its size a little and back (ease out back)
            let k = u - 1.0;
            let scale = (1.0 + 2.7 * k * k * k + 1.7 * k * k).max(0.0);
            if u > 0.0 {
                bubble(&icon_painter, self.account_icon, c, scale, 0.0, 1.0, 1.0, Some(ring));
            }
            if u >= 1.0 {
                self.inflate_at = None;
            }
            moving = true;
        } else {
            bubble(&icon_painter, self.account_icon, c, 1.0, 0.0, 1.0, 1.0, Some(ring));
        }
        if moving {
            ui.ctx().request_repaint();
        }
        crate::guide::mark(ui, "account.icon", slot);
        let font = theme::head(17.0);
        let widths: Vec<f32> = self.order.iter().map(|t| text_width(ui, &t.to_uppercase(), &font) + s(26.0)).collect();
        let strip_w: f32 = widths.iter().sum();
        let now = ui.input(|i| i.time);
        // the glide: 40 % of the way every 15 ms (quicker than Java's 28 %: they dodge at once), for however long
        // the frame took; counted in whole 15 ms steps, frames shorter than that (fast screens) moved nothing
        let dt = (now - self.tab_time).clamp(0.0, 1.0);
        let step = (1.0 - 0.6f64.powf(dt / 0.015)) as f32;
        self.tab_time = now;
        let mut target = 0.0;
        let mut moving = false;
        for (t, w) in self.order.iter().zip(&widths) {
            let x = self.tab_x.entry(t.clone()).or_insert(target);
            if self.dragged.as_ref().is_some_and(|d| d.0 == *t) {
                *x = self.dragged.as_ref().map_or(target, |d| d.2);
            } else {
                *x += (target - *x) * step;
                if (target - *x).abs() < 0.5 {
                    *x = target;
                } else {
                    moving = true;
                }
            }
            target += w;
        }
        if moving {
            ui.ctx().request_repaint();
        }
        // the dragged tab last, above the ones it passes
        let mut drawn: Vec<(String, f32)> = self.order.iter().cloned().zip(widths.iter().copied()).collect();
        if let Some(d) = &self.dragged
            && let Some(i) = drawn.iter().position(|(t, _)| *t == d.0)
        {
            let it = drawn.remove(i);
            drawn.push(it);
        }
        let mut under: Option<Rect> = None;
        for (title, w) in drawn {
            let label = title.to_uppercase();
            let x = row.left() + self.tab_x.get(&title).copied().unwrap_or(0.0);
            let r = Rect::from_min_size(pos2(x, row.top()), vec2(w, TAB_H));
            let resp = ui.interact(r, ui.scope_id().with(("tab", &title)), Sense::click_and_drag());
            if resp.drag_started()
                && let Some(q) = resp.interact_pointer_pos()
            {
                self.dragged = Some((title.clone(), q.x - x, x - row.left()));
                // a new drag: no way yet
                ui.data_mut(|m| m.remove::<(f32, f32)>(ui.scope_id().with("tab-drag-dir")));
            }
            if resp.dragged()
                && let Some(q) = ui.input(|i| i.pointer.interact_pos())
                && let Some(d) = self.dragged.as_mut().filter(|d| d.0 == title)
            {
                // it follows the mouse; the neighbour on the side it moves to dodges once it reaches into it by a
                // little (not only past its centre), so none hides under it
                d.2 = (q.x - row.left() - d.1).clamp(0.0, (strip_w - w).max(0.0));
                let (dl, dr) = (d.2, d.2 + w);
                // which way it goes, over a few pixels (a twitch back does not swap again)
                let dir_id = ui.scope_id().with("tab-drag-dir");
                let (mut anchor, mut dir): (f32, f32) = ui.data(|m| m.get_temp(dir_id)).unwrap_or((d.2, 0.0));
                if (d.2 - anchor).abs() > s(3.0) {
                    dir = (d.2 - anchor).signum();
                    anchor = d.2;
                }
                ui.data_mut(|m| m.insert_temp(dir_id, (anchor, dir)));
                let reach = s(14.0);
                // each tab's width by its title (the order changes below)
                let width_of: std::collections::HashMap<String, f32> = self.order.iter().cloned().zip(widths.iter().copied()).collect();
                while let Some(i) = self.order.iter().position(|t| *t == title) {
                    let slot: f32 = self.order[..i].iter().map(|t| width_of.get(t).copied().unwrap_or(0.0)).sum();
                    if dir > 0.0 && i + 1 < self.order.len() && dr > slot + w + reach {
                        self.order.swap(i, i + 1);
                    } else if dir < 0.0 && i > 0 && dl < slot - reach {
                        self.order.swap(i, i - 1);
                    } else {
                        break;
                    }
                }
                ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
                ui.ctx().request_repaint();
            }
            if resp.drag_stopped() {
                self.dragged = None; // glides into its slot
                self.order_changed = true;
                ui.ctx().request_repaint();
            }
            let on = title == self.selected;
            let bg = if on {
                p.paper
            } else if resp.hovered() {
                p.header
            } else {
                p.sand
            };
            painter.rect_filled(r, 0.0, bg);
            let underline = s(3.0);
            if on {
                under = Some(r);
            }
            painter.rect_filled(Rect::from_min_max(pos2(r.right() - 1.0, r.top()), r.max), 0.0, Color32::BLACK);
            let (tw, th) = (jtext::width(&painter, &label, &font), jtext::height(&painter, &font));
            let top = r.top() + ((TAB_H - underline - th) / 2.0).floor();
            let left = r.left() + ((w - 1.0 - tw) / 2.0).floor();
            jtext::draw(&painter, pos2(left, top), Align2::LEFT_TOP, &label, &font, if on { p.gold } else { p.ink_soft });
            if resp.clicked() {
                self.selected = title.clone();
            }
        }
        // the selected tab's bar: round-ended, gliding over to the tab clicked
        if let Some(r) = under {
            let (h, inset) = (s(4.0), s(6.0));
            let ctx = ui.ctx();
            // stiff: right with its tab while that is dragged, quick to another one clicked
            let glide = if self.dragged.as_ref().is_some_and(|d| d.0 == self.selected) { 0.0 } else { 0.1 };
            let l = ctx.animate_value_with_time(ui.scope_id().with("tab-bar-l"), r.left() + inset, glide);
            let rr = ctx.animate_value_with_time(ui.scope_id().with("tab-bar-r"), r.right() - 1.0 - inset, glide);
            // with a focus on it stands on the (lit) focus line, its top corners rounded down into it; without, a pill
            // just above the line
            let focused = self.focus_on.is_some_and(|id| self.focus_boxes.iter().any(|b| b.id == id));
            let t = ctx.animate_bool_with_time(ui.scope_id().with("tab-bar-focus"), focused, 0.18);
            let gap = s(1.0) * (1.0 - t);
            if t < 0.5 {
                let bar = Rect::from_min_max(pos2(l, r.bottom() - h - gap), pos2(rr.max(l + h), r.bottom() - gap));
                painter.rect_filled(bar, h / 2.0, p.gold);
            } else {
                // the top half of a pill, cut along its middle and sitting on the focus line: a quarter circle at
                // each end, flat on the line
                let (rad, base) = (s(3.5), r.bottom());
                let rr = rr.max(l + 2.0 * rad);
                let mut pts = Vec::new();
                const STEPS: usize = 8;
                for k in 0..=STEPS {
                    let a = std::f32::consts::PI + std::f32::consts::FRAC_PI_2 * k as f32 / STEPS as f32;
                    pts.push(pos2(l + rad + rad * a.cos(), base + rad * a.sin()));
                }
                for k in 0..=STEPS {
                    let a = std::f32::consts::PI * 1.5 + std::f32::consts::FRAC_PI_2 * k as f32 / STEPS as f32;
                    pts.push(pos2(rr - rad + rad * a.cos(), base + rad * a.sin()));
                }
                painter.add(egui::Shape::convex_polygon(pts, p.gold, Stroke::NONE));
            }
        }
        // the notifications bell at the right end of the tab row
        let bell = Rect::from_min_size(pos2(row.right() - 36.0, row.top()), vec2(36.0, TAB_H));
        let bell_resp = ui.interact(bell, ui.scope_id().with("bell"), Sense::click());
        let hover = bell_resp.hovered();
        if bell_resp.clicked() {
            self.bell_open = !self.bell_open;
            self.clicked_bell = self.bell_open;
        }
        let bell_resp = bell_resp.on_hover_text("Notifications");
        let _ = bell_resp;
        paint_bell(&painter, bell.center(), if hover { p.ink } else { p.ink.gamma_multiply(190.0 / 255.0) });
        if self.unread {
            // a ring in the background colour sets the dot off the bell
            let (x, y) = ((bell.center().x + 3.0).round(), (bell.center().y - 11.0).round());
            painter.circle_filled(pos2(x + 4.0, y + 4.0), 6.0, p.sand);
            painter.circle_filled(pos2(x + 4.0, y + 4.0), 4.0, Color32::from_rgb(0xE5, 0x48, 0x4D));
        }
        self.focus_row(ui, p, line, bell.left() - 6.0);
        if self.bell_open {
            // Java's popup menu under the bell, its right edge at the bell's
            let area = egui::Area::new(egui::Id::unique("bell-menu"))
                .order(egui::Order::Foreground)
                .pivot(Align2::RIGHT_TOP)
                .fixed_pos(pos2(bell.right(), bell.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE.fill(p.paper).stroke(Stroke::new(1.0, p.line)).inner_margin(4.0).show(ui, |ui| {
                        let f = theme::body(18.0);
                        if self.notifications.is_empty() {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("No notifications").font(f.clone()).color(fixed::MUTED));
                                ui.add_space(10.0);
                            });
                            ui.add_space(6.0);
                        }
                        for (i, (title, text)) in self.notifications.iter().enumerate() {
                            let resp =
                                egui::Frame::NONE.inner_margin(egui::Margin { left: 8, right: 12, top: 6, bottom: 6 }).show(ui, |ui| {
                                    ui.label(egui::RichText::new(title).font(f.clone()).strong().color(p.ink));
                                    ui.label(egui::RichText::new(text).font(f.clone()).color(Color32::from_rgb(0x9A, 0x9A, 0x9A)));
                                });
                            let r = resp.response.rect;
                            let click = ui.interact(r, ui.scope_id().with(("bell-item", i)), Sense::click());
                            if click.hovered() {
                                ui.painter().rect_filled(r, 0.0, p.sand.gamma_multiply(0.35));
                            }
                            if click.clicked() {
                                self.clicked_notification = Some(i);
                            }
                        }
                    });
                });
            if self.clicked_notification.is_some() || (area.response.clicked_elsewhere() && !bell_resp_contains(ui, bell)) {
                self.bell_open = false;
            }
        }

        // the status bar
        let bar = Rect::from_min_max(pos2(all.left(), all.bottom() - STATUS_H), all.max);
        painter.rect_filled(bar, 0.0, p.line);
        let label = theme::head(16.0);
        let mut lx = bar.left() + s(8.0);
        let square = |x: f32, c: Color32| {
            painter.rect_filled(Rect::from_min_size(pos2(x, bar.center().y - 5.0), vec2(10.0, 10.0)), 0.0, c);
        };
        square(lx, if self.sniffing { fixed::GREEN } else { fixed::STONE });
        lx += 10.0 + s(8.0);
        let r = text(
            ui,
            pos2(lx, bar.center().y),
            Align2::LEFT_CENTER,
            if self.sniffing { "SNIFFING" } else { "SNIFFER OFF" },
            label.clone(),
            p.ink,
        );
        lx = r.right() + s(8.0) + 24.0;
        let (color, server) = match self.server {
            Server::NotConfigured => (fixed::STONE, "NO SERVER CONFIGURED YET"),
            Server::Offline => (fixed::RED, "NO SERVER CONNECTION"),
            Server::Connected => (fixed::GREEN, "CONNECTED"),
        };
        square(lx, color);
        let r = text(ui, pos2(lx + 10.0 + s(8.0), bar.center().y), Align2::LEFT_CENTER, server, label.clone(), p.ink);
        let zone = Rect::from_min_max(pos2(lx, bar.top()), pos2(r.right(), bar.bottom()));
        crate::widgets::tip(ui, zone, "server-tip", &self.server_tip);
        if ui.interact(zone, ui.scope_id().with("server"), Sense::click()).clicked() {
            self.clicked_server = true;
        }
        // the testing game, or another player's records
        if let Some((what, tip)) = &self.playing {
            let lx = r.right() + s(8.0) + 24.0;
            square(lx, fixed::GOLD);
            let r = text(ui, pos2(lx + 10.0 + s(8.0), bar.center().y), Align2::LEFT_CENTER, what, label.clone(), p.ink);
            let zone = Rect::from_min_max(pos2(lx, bar.top()), pos2(r.right(), bar.bottom()));
            crate::widgets::tip(ui, zone, "playing-tip", tip);
        }

        let mut rx = bar.right();
        let buttons = [
            (if self.sniffing { "STOP SNIFFER" } else { "START SNIFFER" }, 0),
            (if self.overlays_on { "HIDE OVERLAY" } else { "SHOW OVERLAY" }, 1),
            (self.update_text.as_str(), 2),
        ];
        for (i, (t, which)) in buttons.iter().enumerate() {
            if i > 0 {
                rx -= 6.0;
            }
            // the update button keeps the width of its longest text
            let widest = if *which == 2 { "UPDATE AVAILABLE" } else { t };
            let w = text_width(ui, widest, &label) + 2.0 * s(10.0) + 2.0;
            let r = Rect::from_min_max(pos2(rx - w, bar.top() + 3.0), pos2(rx, bar.bottom() - 3.0));
            let resp = ui.interact(r, ui.scope_id().with(("status", which)), Sense::click());
            let resp = match which {
                1 => resp.on_hover_text("Hides the overlays that are on, or shows them again (each is set up under Battles > Overlay)"),
                2 => resp.on_hover_text(if self.update_tip.is_empty() {
                    "Check for a new Loot Gobbler version"
                } else {
                    self.update_tip.as_str()
                }),
                _ => resp,
            };
            if *which == 0 {
                crate::guide::mark(ui, "sniffer", r);
            }
            let fill = if resp.is_pointer_button_down_on() {
                p.gold_dark
            } else if resp.hovered() {
                p.gold_hover
            } else {
                p.gold
            };
            if *which == 2 && self.update_look != UpdateLook::Normal {
                update_button(ui, p, r, t, &label, self.update_look, self.update_progress, resp.is_pointer_button_down_on());
            } else {
                painter.rect(r, 0.0, fill, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
                text(ui, r.center(), Align2::CENTER_CENTER, t, label.clone(), p.on_accent);
            }
            if resp.clicked() {
                match which {
                    0 => self.clicked_sniffer = true,
                    1 => self.clicked_overlay = true,
                    _ => self.clicked_updates = true,
                }
            }
            rx -= w;
        }
        let m = fixed::MUTED;
        let vr = text(
            ui,
            pos2(rx - 12.0, bar.center().y),
            Align2::RIGHT_CENTER,
            &self.version,
            label,
            Color32::from_rgba_unmultiplied(m.r(), m.g(), m.b(), 110),
        );
        // a build from source until the app is released (Java `stable`)
        crate::widgets::tip(ui, vr, "version-tip", "Development build (run from source, not a published release)");

        let content = Rect::from_min_max(pos2(all.left(), line.bottom()), pos2(all.right(), bar.top()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content));
        child.set_clip_rect(content);
        view(&mut child, &self.selected.clone());
        // without the system's frame: the edges and corners resize the window (above everything else)
        if !ui.input(|i| i.viewport().maximized.unwrap_or(false)) {
            use egui::{CursorIcon as C, ResizeDirection as D};
            let (e, k) = (5.0, 12.0);
            let zones = [
                (Rect::from_min_max(all.min, pos2(all.left() + k, all.top() + k)), D::NorthWest, C::ResizeNwSe),
                (Rect::from_min_max(pos2(all.right() - k, all.top()), pos2(all.right(), all.top() + k)), D::NorthEast, C::ResizeNeSw),
                (Rect::from_min_max(pos2(all.left(), all.bottom() - k), pos2(all.left() + k, all.bottom())), D::SouthWest, C::ResizeNeSw),
                (Rect::from_min_max(pos2(all.right() - k, all.bottom() - k), all.max), D::SouthEast, C::ResizeNwSe),
                (Rect::from_min_max(all.min, pos2(all.right(), all.top() + e)), D::North, C::ResizeVertical),
                (Rect::from_min_max(pos2(all.left(), all.bottom() - e), all.max), D::South, C::ResizeVertical),
                (Rect::from_min_max(all.min, pos2(all.left() + e, all.bottom())), D::West, C::ResizeHorizontal),
                (Rect::from_min_max(pos2(all.right() - e, all.top()), all.max), D::East, C::ResizeHorizontal),
            ];
            let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("lg-resize"));
            let edges = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(all));
            for (i, (r, dir, cursor)) in zones.into_iter().enumerate() {
                let resp = edges.interact(r, edges.scope_id().with(("resize", i)), Sense::drag()).on_hover_cursor(cursor);
                if resp.drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
                }
            }
        }
    }
}

/// Between two colours (`t` 0 is `a`).
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// A box standing on the focus line: square at the bottom (cut at `base`), rounded above; with `shadow` it is raised.
fn standing(painter: &egui::Painter, r: Rect, base: f32, fill: Color32, stroke: Stroke, shadow: f32) {
    let clip = painter.with_clip_rect(Rect::from_min_max(pos2(r.left() - 12.0, r.top() - 12.0), pos2(r.right() + 12.0, base)));
    let round = egui::CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 };
    let shape = Rect::from_min_max(r.min, pos2(r.right(), base + 10.0));
    for i in (1..=6).rev() {
        let a = (shadow * 70.0 * (1.0 - (i - 1) as f32 / 6.0)).round() as u8;
        if a > 0 {
            clip.rect_filled(shape.translate(vec2(0.0, -2.0)).expand(i as f32), round, Color32::from_black_alpha(a / 3));
        }
    }
    clip.rect(shape, round, fill, stroke, StrokeKind::Inside);
}

/// How long a new focus box takes to pop up (s).
const APPEAR_S: f64 = 0.45;

/// An ease out with a little overshoot (past 1, then back): 0 at 0, 1 at 1.
fn pop(x: f32) -> f32 {
    const C1: f32 = 1.70158;
    const C3: f32 = C1 + 1.0;
    let x = x - 1.0;
    1.0 + C3 * x * x * x + C1 * x * x
}

/// A cross ("x") of half-size `r` around `c`.
fn paint_cross(painter: &egui::Painter, c: Pos2, r: f32, st: Stroke) {
    painter.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)], st);
    painter.line_segment([pos2(c.x - r, c.y + r), pos2(c.x + r, c.y - r)], st);
}

impl Shell {
    /// The focus line, and standing on it before `right` (the bell) the focus boxes, a click turning one on or off
    /// again; the one picked taller, wider and above the others. At the row's right end
    /// the cross: a box dropped on it leaves the row, and a click on it gives every box its own cross (again: done).
    fn focus_row(&mut self, ui: &Ui, p: &Palette, line: Rect, right: f32) {
        const OVERLAP: f32 = 8.0;
        const CROSS_VIS: f32 = 30.0;
        /// How far a box's own cross (deleting mode) stands in from its right edge, past the next box's overlap.
        const OWN_CROSS: f32 = 26.0;
        const TUCK: f32 = 14.0;
        let painter = ui.painter().clone();
        let ctx = ui.ctx().clone();
        let on = self.focus_on.filter(|id| self.focus_boxes.iter().any(|b| b.id == *id));
        let lit = ctx.animate_bool_with_time(ui.scope_id().with("focus-line"), on.is_some(), 0.2);
        painter.rect_filled(line, 0.0, mix(p.gold.gamma_multiply(0.28), p.gold, lit));
        if lit > 0.0 {
            // its glow, under it
            for i in 0..4 {
                let a = 0.22 * lit * (1.0 - i as f32 / 4.0);
                painter.rect_filled(
                    Rect::from_min_size(pos2(line.left(), line.bottom() + i as f32), vec2(line.width(), 1.0)),
                    0.0,
                    p.gold.gamma_multiply(a),
                );
            }
        }
        // a box new in the row pops up out of the line (the ones there when the app started just stand)
        let now = ui.input(|i| i.time);
        let first_frame = self.focus_seen.is_none();
        let seen = self.focus_seen.get_or_insert_with(Default::default);
        // (one that left the row is forgotten, so it pops up again when it comes back)
        seen.retain(|id, _| self.focus_boxes.iter().any(|b| b.id == *id));
        for b in &self.focus_boxes {
            seen.entry(b.id).or_insert(if first_frame { f64::NEG_INFINITY } else { now });
        }
        let appear: Vec<f32> = self.focus_boxes.iter().map(|b| ((now - seen[&b.id]) / APPEAR_S).clamp(0.0, 1.0) as f32).collect();
        if appear.iter().any(|a| *a < 1.0) {
            ctx.request_repaint();
        }
        if self.focus_boxes.is_empty() {
            self.focus_deleting = false;
            return;
        }
        let deleting = ctx.animate_bool_with_time(ui.scope_id().with("focus-deleting"), self.focus_deleting, 0.18);
        // the boxes stand on the line (their bottom at its top)
        let base = line.top();
        // each box: how far it is the one picked (animated), its sizes and width
        struct Laid {
            t: f32,
            icon: f32,
            title: FontId,
            sub: FontId,
            w: f32,
        }
        let laid: Vec<Laid> = self
            .focus_boxes
            .iter()
            .zip(&appear)
            .map(|(b, a)| {
                // eased in and out; the width blended between the two ends' (measuring every in-between font size made
                // it twitch), the text growing smoothly
                let raw = ctx.animate_bool_with_time(ui.scope_id().with(("focus-box", b.id)), on == Some(b.id), 0.22);
                let t = raw * raw * (3.0 - 2.0 * raw);
                let width = |title: &FontId, sub: &FontId, icon: f32, extra: f32| {
                    6.0 + icon + 8.0 + jtext::width(&painter, &b.title, title).max(jtext::width(&painter, &b.sub, sub)) + 12.0 + extra
                };
                let (w0, w1) =
                    (width(&theme::body(17.0), &theme::body(13.0), 26.0, 0.0), width(&theme::body(20.0), &theme::body(15.0), 36.0, 4.0));
                let (title, sub) = (theme::body(17.0 + 3.0 * t), theme::body(13.0 + 2.0 * t));
                let icon = 26.0 + 10.0 * t;
                // a new one makes its room first (the others move aside), smoothly
                let room = a * a * (3.0 - 2.0 * a);
                Laid { t, icon, w: (w0 + (w1 - w0) * t) * room, title, sub }
            })
            .collect();
        // all at the right end, the cross after them; a box dragged follows the pointer, the others make room
        let total = CROSS_VIS + laid.iter().map(|l| l.w).sum::<f32>() - OVERLAP * (laid.len() - 1) as f32;
        let start = right - total;
        let first = start;
        // the cross's visible part, after the last box (its left tucked under it)
        let cross_x = right - CROSS_VIS;
        let mut seq: Vec<usize> = (0..laid.len()).collect();
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let dragged = self.focus_drag.and_then(|(id, grab)| self.focus_boxes.iter().position(|b| b.id == id).map(|i| (i, grab)));
        let mut drag_left = None;
        // the box dragged over the cross (covering 80% of it or more): red, and it leaves the row when let go there
        let over_cross = match (dragged, pointer) {
            (Some((di, grab)), Some(q)) => {
                let left = (q.x - grab).clamp(first - laid[di].w / 2.0, right - laid[di].w / 2.0);
                let covered = ((left + laid[di].w).min(right) - left.max(cross_x)).max(0.0);
                covered >= CROSS_VIS * 0.8
            }
            _ => false,
        };
        if let (Some((di, grab)), Some(q)) = (dragged, pointer) {
            let left = (q.x - grab).clamp(first - laid[di].w / 2.0, right - laid[di].w / 2.0);
            drag_left = Some(left);
            // it moves freely; a box beside it that it covers by more than 55% of that box's width (where that box
            // stands now) goes over to its other side; dragged back, the same 55% swaps them back (over the cross
            // the others keep their places)
            let ids_now: Vec<i32> = self.focus_boxes.iter().map(|b| b.id).collect();
            let kept = self.focus_drag_seq.get_or_insert_with(|| ids_now.clone());
            kept.retain(|id| ids_now.contains(id));
            for id in &ids_now {
                if !kept.contains(id) {
                    kept.push(*id);
                }
            }
            let mut order: Vec<usize> = kept.iter().filter_map(|id| ids_now.iter().position(|x| x == id)).collect();
            if !over_cross {
                const SWAP: f32 = 0.55;
                let covers = |a: f32, aw: f32, b: f32, bw: f32| ((a + aw).min(b + bw) - a.max(b)).max(0.0) >= bw * SWAP;
                for _ in 0..laid.len() {
                    let mut slot = vec![0.0; laid.len()];
                    let mut x = first;
                    for &i in &order {
                        slot[i] = x;
                        x += laid[i].w - OVERLAP;
                    }
                    let Some(at) = order.iter().position(|i| *i == di) else { break };
                    if let Some(&next) = order.get(at + 1)
                        && covers(left, laid[di].w, slot[next], laid[next].w)
                    {
                        order.swap(at, at + 1);
                    } else if at > 0 && covers(left, laid[di].w, slot[order[at - 1]], laid[order[at - 1]].w) {
                        order.swap(at, at - 1);
                    } else {
                        break;
                    }
                }
                *kept = order.iter().map(|i| ids_now[*i]).collect();
            }
            seq = order;
        } else {
            self.focus_drag_seq = None;
        }
        let mut xs = vec![0.0; laid.len()];
        let mut x = first;
        for &i in &seq {
            // each right after the ones before as wide as they are now, so place and size change together (one
            // diagonal move); the one dragged right under the pointer
            xs[i] = match (dragged, drag_left) {
                (Some((di, _)), Some(left)) if di == i => left,
                _ => x,
            };
            x += laid[i].w - OVERLAP;
        }
        // while one is dragged (and until all have arrived after), the others glide to their new places (they
        // jumped there at once)
        if dragged.is_some() && self.focus_glide.is_none() {
            let at = self.focus_boxes.iter().zip(&xs).map(|(b, x)| (b.id, *x)).collect();
            self.focus_glide = Some((at, ui.input(|i| i.time)));
        }
        if let Some((at, last)) = &mut self.focus_glide {
            let now = ui.input(|i| i.time);
            let step = (1.0 - 0.75f64.powf((now - *last).clamp(0.0, 1.0) / 0.015)) as f32;
            *last = now;
            let mut moving = false;
            for (i, b) in self.focus_boxes.iter().enumerate() {
                if dragged.is_some_and(|(di, _)| di == i) {
                    at.insert(b.id, xs[i]);
                    continue;
                }
                let cur = at.entry(b.id).or_insert(xs[i]);
                *cur += (xs[i] - *cur) * step;
                if (xs[i] - *cur).abs() < 0.5 {
                    *cur = xs[i];
                } else {
                    moving = true;
                }
                xs[i] = *cur;
            }
            if moving {
                ctx.request_repaint();
            } else if dragged.is_none() {
                self.focus_glide = None;
            }
        }
        // the cross, behind the last box: red while it is on, or a box is dragged over it
        let cross_r = Rect::from_min_max(pos2(cross_x - TUCK, base - BOX_H), pos2(right, base));
        crate::guide::mark(ui, "focus.cross", Rect::from_min_max(pos2(cross_x, base - BOX_H), pos2(right, base)));
        let cross_resp = ui
            .interact(Rect::from_min_max(pos2(cross_x, base - BOX_H), pos2(right, base)), ui.scope_id().with("focus-cross"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(if self.focus_deleting {
                "Done taking boxes out"
            } else {
                "Take boxes out of the row: drop one here, or click for a cross on each"
            });
        let red = self.focus_deleting || over_cross;
        let cross_ink = if red {
            fixed::RED
        } else if cross_resp.hovered() {
            p.gold_hover
        } else {
            fixed::MUTED
        };
        let cross_edge = p.gold.gamma_multiply(0.45);
        standing(&painter, cross_r, base, mix(p.sand, p.header, 0.35), Stroke::new(1.5, cross_edge), 0.0);
        let cc = pos2(cross_x + CROSS_VIS / 2.0, base - BOX_H / 2.0);
        paint_cross(&painter, cc, 5.5, Stroke::new(2.2, cross_ink));
        if cross_resp.clicked() {
            self.focus_deleting = !self.focus_deleting;
        }
        // the boxes right to left, each under the one left of it (the leftmost on top); the one picked above them,
        // the one dragged on top
        let drag_i = dragged.map(|(i, _)| i);
        let mut order: Vec<usize> =
            seq.iter().rev().copied().filter(|i| on != Some(self.focus_boxes[*i].id) && Some(*i) != drag_i).collect();
        order.extend(seq.iter().copied().filter(|i| on == Some(self.focus_boxes[*i].id) && Some(*i) != drag_i));
        order.extend(drag_i);
        let ids: Vec<i32> = seq.iter().map(|i| self.focus_boxes[*i].id).collect();
        for i in order {
            let (b, l) = (&self.focus_boxes[i], &laid[i]);
            let h = BOX_H + (BOX_ON_H - BOX_H) * l.t;
            // rising out of the line with a little overshoot (a pop), hidden below it
            let rise = pop(appear[i]);
            let r = Rect::from_min_size(pos2(xs[i], base - h * rise), vec2(l.w, h));
            let painter = painter.with_clip_rect(Rect::from_min_max(pos2(f32::NEG_INFINITY, f32::NEG_INFINITY), pos2(f32::INFINITY, base)));
            let picked = on == Some(b.id);
            // the tours point at a period in focus (picked on the Playbag's chart: its id below zero)
            if picked && b.id < 0 {
                crate::guide::mark(ui, "focus.period", r);
            }
            let resp = ui
                .interact(r, ui.scope_id().with(("focus-box-click", b.id)), Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            // drag it sideways to give it another place in the row
            if resp.drag_started()
                && let Some(q) = pointer
            {
                self.focus_drag = Some((b.id, q.x - r.left()));
            }
            if resp.dragged() {
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                ctx.request_repaint();
            }
            if resp.drag_stopped() && self.focus_drag.is_some_and(|(id, _)| id == b.id) {
                self.focus_drag = None;
                if over_cross {
                    self.deleted_focus = Some(b.id);
                } else {
                    self.focus_order = Some(ids.clone());
                }
            }
            let resp = if picked {
                resp.on_hover_text("The focus: click to leave it (drag to move it)")
            } else {
                resp.on_hover_text(format!("Focus on this {} (drag to move it)", b.sub))
            };
            // the outlines as the line they stand on: gold while a focus is on, the line's dim gold without one; the
            // one picked thicker (below), a hovered one lit
            let line_edge = mix(p.gold.gamma_multiply(0.28), p.gold, lit);
            let edge = if resp.hovered() && l.t < 0.5 { p.gold_hover } else { line_edge };
            // over the cross: red all round, to go when let go
            let doomed = over_cross && drag_i == Some(i);
            let edge = if doomed { fixed::RED } else { edge };
            standing(
                &painter,
                r,
                base,
                mix(mix(p.sand, p.header, 0.5), p.header, l.t),
                Stroke::new(if doomed { 2.5 } else { 1.5 + 1.0 * l.t }, edge),
                l.t,
            );
            let ir = Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - l.icon / 2.0), vec2(l.icon, l.icon));
            if let Some(t) = b.icon {
                painter.image(
                    t,
                    ir,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::from_white_alpha((190.0 + 65.0 * l.t) as u8),
                );
            }
            let tx = ir.right() + 8.0;
            let (th, sh) = (jtext::height(&painter, &l.title), jtext::height(&painter, &l.sub));
            let ty = r.center().y - (th + sh) / 2.0;
            jtext::draw(&painter, pos2(tx, ty), Align2::LEFT_TOP, &b.title, &l.title, mix(p.ink_soft, p.ink, l.t));
            jtext::draw(&painter, pos2(tx, ty + th), Align2::LEFT_TOP, &b.sub, &l.sub, mix(fixed::MUTED, p.gold, l.t));
            // its own cross over its right end (the box as wide as ever), in the deleting mode; on a dark patch so it
            // reads over the text
            if deleting > 0.01 {
                // clear of the next box's overlap
                let c = pos2(r.right() - OVERLAP - OWN_CROSS / 2.0, r.center().y);
                painter.circle_filled(c, 10.0 * deleting, p.header.gamma_multiply(0.9 * deleting));
                let hit = Rect::from_center_size(c, vec2(18.0, 18.0));
                let own = ui
                    .interact(hit, ui.scope_id().with(("focus-own-cross", b.id)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Take it out of the row");
                let ink = if own.hovered() { crate::widgets::brighter(fixed::RED) } else { fixed::RED };
                paint_cross(&painter, c, 5.0 * deleting, Stroke::new(2.6, ink.gamma_multiply(deleting)));
                if own.clicked() && self.focus_deleting {
                    self.deleted_focus = Some(b.id);
                }
            }
            // a click toggles it: on, or off again
            if resp.clicked() {
                self.clicked_focus = Some(if picked { None } else { Some(b.id) });
            }
        }
    }
}

/// Java `UpdateButton.paintComponent` and the status bar's glow: dark while busy; hover-gold with a pulsing glow
/// around it and a glint sliding across when an update is available; a gold progress fill while downloading.
fn update_button(ui: &Ui, p: &Palette, r: Rect, t: &str, font: &FontId, look: UpdateLook, progress: f32, pressed: bool) {
    let painter = ui.painter();
    let time = ui.input(|i| i.time);
    match look {
        UpdateLook::Busy => {
            painter.rect(r, 0.0, p.gold_dark, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
            text(ui, r.center(), Align2::CENTER_CENTER, t, font.clone(), p.on_accent);
        }
        UpdateLook::Downloading => {
            painter.rect_filled(r, 0.0, p.header);
            text(ui, r.center(), Align2::CENTER_CENTER, t, font.clone(), p.ink);
            let fill = Rect::from_min_size(r.min, vec2((r.width() * progress.clamp(0.0, 1.0)).round(), r.height()));
            painter.rect_filled(fill, 0.0, p.gold);
            // the text dark on the gold part
            jtext::draw(&painter.with_clip_rect(fill), r.center(), Align2::CENTER_CENTER, t, font, p.on_accent);
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        _ => {
            // the glow: rings from the outside in, strongest next to the button, one slow pulse every 1.6 s
            let pulse = 0.35 + 0.65 * (0.5 - 0.5 * (std::f64::consts::TAU * time / 1.6).cos()) as f32;
            let g = p.gold_hover;
            for i in (1..=7).rev() {
                let falloff = 1.0 - (i - 1) as f32 / 7.0;
                let a = (255.0 * pulse * 0.45 * falloff * falloff).round() as u8;
                painter.rect_stroke(
                    r.expand(i as f32 - 0.5),
                    0.0,
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), a)),
                    StrokeKind::Middle,
                );
            }
            painter.rect(r, 0.0, if pressed { p.gold_dark } else { p.gold_hover }, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
            text(ui, r.center(), Align2::CENTER_CENTER, t, font.clone(), p.on_accent);
            // a glint sliding across every 3.2 s (resting the first half of each cycle)
            let c = (time % 3.2) / 3.2;
            if (0.55..=0.85).contains(&c) {
                let q = (c - 0.55) / 0.30;
                let q = if q < 0.5 { 2.0 * q * q } else { 1.0 - 2.0 * (1.0 - q) * (1.0 - q) } as f32;
                let (band, slant) = (22.0, r.height() / 3.0);
                let x = r.left() - band - slant + q * (r.width() + 2.0 * band + 2.0 * slant);
                let light = Color32::from_rgba_unmultiplied(255, 250, 225, 215);
                let clear = Color32::from_rgba_unmultiplied(255, 250, 225, 0);
                let clip = painter.with_clip_rect(r);
                let mut mesh = egui::Mesh::default();
                for (dx, col) in [(0.0, clear), (band * 0.45, light), (band * 0.55, light), (band, clear)] {
                    mesh.colored_vertex(pos2(x + dx + slant, r.top()), col);
                    mesh.colored_vertex(pos2(x + dx - slant, r.bottom()), col);
                }
                for k in 0..3u32 {
                    let i = 2 * k;
                    mesh.add_triangle(i, i + 1, i + 2);
                    mesh.add_triangle(i + 1, i + 3, i + 2);
                }
                clip.add(egui::Shape::mesh(mesh));
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
}

/// Whether the pointer is on the bell (its own click toggles the list).
fn bell_resp_contains(ui: &Ui, bell: Rect) -> bool {
    ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| bell.contains(p))
}

/// Java `NotificationBell`: a dome widening to a flared rim, the clapper below, a knob on top.
fn paint_bell(painter: &egui::Painter, c: Pos2, color: Color32) {
    use egui::epaint::{CubicBezierShape, PathShape};
    let pt = |x: f32, y: f32| pos2(c.x + x, c.y + y);
    let curves = [
        [pt(-7.0, 4.0), pt(-6.0, 1.0), pt(-6.0, -1.0), pt(-6.0, -3.0)],
        [pt(-6.0, -3.0), pt(-6.0, -7.0), pt(-3.5, -9.0), pt(0.0, -9.0)],
        [pt(0.0, -9.0), pt(3.5, -9.0), pt(6.0, -7.0), pt(6.0, -3.0)],
        [pt(6.0, -3.0), pt(6.0, -1.0), pt(6.0, 1.0), pt(7.0, 4.0)],
    ];
    let mut points = Vec::new();
    for b in curves {
        let shape = CubicBezierShape::from_points_stroke(b, false, Color32::TRANSPARENT, Stroke::NONE);
        points.extend(shape.flatten(Some(0.2)));
    }
    painter.add(PathShape::convex_polygon(points, color, Stroke::NONE));
    painter.rect_filled(Rect::from_min_size(pt(-8.5, 3.5), vec2(17.0, 2.5)), 1.0, color);
    painter.add(egui::Shape::ellipse_filled(pt(0.0, 8.5), vec2(2.5, 2.0), color));
    painter.circle_filled(pt(0.0, -9.5), 1.5, color);
}

/// A popup menu's width (the Info menu), its rows' height and the space around them (Java's FlatLaf menus).
const MENU_W: f32 = 200.0;
const MENU_ROW_H: f32 = 36.0;
const MENU_PAD: f32 = 5.0;

fn menu_frame(p: &Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(p.paper)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(0, MENU_PAD as i8))
}

/// One row of a popup menu: gold under the pointer (or while its submenu is open), the label inset from the left,
/// a thin chevron for a submenu; greyed out when not available.
fn menu_row(ui: &mut Ui, p: &Palette, w: f32, label: &str, on: bool, sub: bool, lit: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(w, MENU_ROW_H), if on { Sense::click() } else { Sense::hover() });
    let painter = ui.painter();
    let gold = on && (lit || resp.hovered());
    if gold {
        painter.rect_filled(r.shrink2(vec2(MENU_PAD, 0.0)), 3.0, p.gold);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ink = if !on {
        fixed::MUTED
    } else if gold {
        p.on_accent
    } else {
        p.ink
    };
    jtext::draw(painter, pos2(r.left() + 28.0, r.center().y), Align2::LEFT_CENTER, label, &theme::body(18.0), ink);
    if sub {
        let c = pos2(r.right() - 18.0, r.center().y);
        let st = Stroke::new(1.5, ink);
        painter.line_segment([pos2(c.x - 3.0, c.y - 6.0), pos2(c.x + 3.0, c.y)], st);
        painter.line_segment([pos2(c.x + 3.0, c.y), pos2(c.x - 3.0, c.y + 6.0)], st);
    }
    resp
}

fn menu_separator(ui: &mut Ui, p: &Palette, w: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(w, 11.0), Sense::hover());
    ui.painter().line_segment([pos2(r.left(), r.center().y), pos2(r.right(), r.center().y)], Stroke::new(1.0, p.line));
}

/// The pop's spread and fade, the blowing up after the bar closed (s; the dent before it: the bar's press).
const POP_BURST: f32 = 0.16;
const INFLATE: f32 = 0.26;

/// The account bubble: its frame (when `ring`), the golden mist in it and the character inside, at a `scale`, dented
/// in from the left by `dent` px and stretched up and down by `sy`; the character's light `alpha`. `ring`: the frame's
/// colour and how far up its laurel leaves are coloured (0 none, 1 all).
#[allow(clippy::too_many_arguments)]
fn bubble(
    painter: &egui::Painter,
    icon: Option<egui::TextureId>,
    c: Pos2,
    scale: f32,
    dent: f32,
    sy: f32,
    alpha: f32,
    ring: Option<(Color32, f32)>,
) {
    const N: usize = 72;
    let shift = dent / 6.0;
    let outline = |r: f32| -> Vec<Pos2> {
        (0..N)
            .map(|k| {
                let a = k as f32 / N as f32 * std::f32::consts::TAU;
                let (cs, sn) = (a.cos(), a.sin());
                pos2(c.x + shift + r * cs + dent * (-cs).max(0.0).powi(3), c.y + r * sy * sn)
            })
            .collect()
    };
    if let Some((col, fire)) = ring {
        painter.add(egui::Shape::closed_line(outline(21.5 * scale), Stroke::new(2.0, col)));
        laurel(
            painter,
            |a, r| {
                let (cs, sn) = ((a - std::f32::consts::FRAC_PI_2).cos(), (a - std::f32::consts::FRAC_PI_2).sin());
                pos2(c.x + shift + r * cs + dent * (-cs).max(0.0).powi(3), c.y + r * sy * sn)
            },
            21.5 * scale,
            col,
            fire,
        );
    }
    // the mist inside the frame only (past it, the slot's square would cut it off)
    crate::widgets::golden_mist_inside(painter, c + vec2(dent / 4.0, 0.0), 21.0 * scale, alpha.min(1.0));
    if let Some(t) = icon {
        // the character clipped to the inside (a skin filling its square loses only its corners): a fan from the middle
        let size = 40.0 * scale;
        let uv = |q: Pos2| pos2(0.5 + (q.x - c.x) / size, 0.5 + (q.y - c.y) / size);
        let tint = Color32::WHITE.gamma_multiply(alpha.clamp(0.0, 1.0));
        let mut mesh = egui::Mesh::with_texture(t);
        let mid = c + vec2(shift, 0.0);
        mesh.vertices.push(egui::epaint::Vertex { pos: mid, uv: uv(mid), color: tint });
        let pts = outline(21.0 * scale);
        for (k, q) in pts.iter().enumerate() {
            mesh.vertices.push(egui::epaint::Vertex { pos: *q, uv: uv(*q), color: tint });
            let next = if k + 1 == N { 1 } else { k as u32 + 2 };
            mesh.add_triangle(0, k as u32 + 1, next);
        }
        painter.add(mesh);
    }
}

/// A laurel wreath on the account bubble: on either side a stem along the rim from the bottom up, leaves in pairs
/// along it (the right branch the left one mirrored). `at(a, r)`: the point at angle `a` from the top (clockwise) and
/// radius `r` on the bubble (dented and stretched like it). `fire`: how far up the leaves are coloured, red at the
/// bottom through orange to yellow at the top (each leaf blending in as the colour reaches it).
fn laurel(painter: &egui::Painter, at: impl Fn(f32, f32) -> Pos2, r: f32, col: Color32, fire: f32) {
    let dark = mix(col, Color32::BLACK, 0.4);
    let light = mix(col, Color32::WHITE, 0.35);
    let fire = fire * fire * (3.0 - 2.0 * fire);
    let (red, orange, yellow) =
        (Color32::from_rgb(0xD0, 0x2E, 0x1C), Color32::from_rgb(0xF0, 0x7A, 0x1E), Color32::from_rgb(0xF6, 0xD0, 0x2C));
    let rim = r + 1.5;
    for side in [-1.0f32, 1.0] {
        let stem: Vec<Pos2> = (0..=33).map(|k| at((172.0 - 4.0 * k as f32).to_radians() * side, rim)).collect();
        painter.add(egui::Shape::line(stem, Stroke::new(1.0, dark)));
        let mut deg = 166.0f32;
        while deg > 50.0 {
            let a = deg.to_radians() * side;
            let base = at(a, rim);
            // along the stem (upwards) and outwards from the middle
            let up = (at(a - 0.05 * side, rim) - base).normalized();
            let outv = (at(a, rim + 1.0) - base).normalized();
            for out in [1.0f32, -1.0] {
                let dir = (up * 0.6 + outv * 0.8 * out).normalized();
                let n = vec2(-dir.y, dir.x);
                let (len, wd) = (r * 0.27, r * 0.10);
                let leaf = |k: f32| -> Vec<Pos2> {
                    (0..=8)
                        .map(|i| {
                            let t = i as f32 / 8.0;
                            base + dir * len * t + n * wd * k * (std::f32::consts::PI * t).sin()
                        })
                        .chain((1..8).rev().map(|i| {
                            let t = i as f32 / 8.0;
                            base + dir * len * t - n * wd * k * (std::f32::consts::PI * t).sin()
                        }))
                        .collect()
                };
                // its height along the branch (0 the bottom, 1 the top) and how coloured it is
                let h = (166.0 - deg) / 116.0;
                let k = ((fire * 1.25 - h) / 0.25).clamp(0.0, 1.0);
                let hot = if h < 0.5 { mix(red, orange, h * 2.0) } else { mix(orange, yellow, h * 2.0 - 1.0) };
                let (leaf_col, leaf_dark, leaf_light) =
                    (mix(col, hot, k), mix(dark, mix(hot, Color32::BLACK, 0.4), k), mix(light, mix(hot, Color32::WHITE, 0.35), k));
                painter.add(egui::Shape::convex_polygon(leaf(1.0), leaf_dark, Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(leaf(0.55), leaf_col, Stroke::NONE));
                painter.line_segment([base + dir * len * 0.15, base + dir * len * 0.6], Stroke::new(0.6, leaf_light));
            }
            deg -= 16.0;
        }
    }
}

/// The bubble popped, `u` of the way (0 the pop, 1 gone): gold drops flying off to the right and up and down,
/// sparkles at first, a flash of mist dying away, the character swelling a little as it fades.
/// The fading character and mist go `under` the bar sliding over them, the drops and sparkles `above` it.
fn popped(under: &egui::Painter, painter: &egui::Painter, icon: Option<egui::TextureId>, c: Pos2, u: f32) {
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    crate::widgets::golden_mist_faded(under, c + vec2(3.0 + 3.0 * out, 0.0), 20.0 + 3.0 * out, 0.8 * (1.0 - u) * (1.0 - u));
    bubble(under, icon, c, 1.05 + 0.07 * out, 0.0, 1.0, 0.6 * (1.0 - u), None);
    const DROPS: usize = 9;
    let gold = Color32::from_rgb(0xE5, 0xB2, 0x3A);
    for k in 0..DROPS {
        let a = (k as f32 / (DROPS - 1) as f32 - 0.5) * std::f32::consts::PI * 1.1;
        let q = c + vec2(a.cos(), a.sin()) * (20.0 + 8.0 * out);
        let size = 2.2 - 1.2 * out;
        let fade = 1.0 - 0.7 * u;
        painter.circle_filled(q, size, gold.gamma_multiply(fade));
        painter.circle_filled(q + vec2(-size * 0.35, -size * 0.35), size * 0.4, Color32::from_rgb(255, 240, 200).gamma_multiply(fade));
    }
    if u < 0.4 {
        let spark = Color32::from_rgb(255, 245, 210).gamma_multiply(1.0 - u / 0.4);
        for (at, s) in [(vec2(12.0, -14.0), 5.0), (vec2(16.0, 10.0), 4.0)] {
            let q = c + at;
            painter.line_segment([q - vec2(s, 0.0), q + vec2(s, 0.0)], Stroke::new(1.0, spark));
            painter.line_segment([q - vec2(0.0, s), q + vec2(0.0, s)], Stroke::new(1.0, spark));
        }
    }
}

/// The window made the system's active one, when only its own process thought it was (opened behind another
/// program's): the system's move of it starts only then. Asked on a press, as the system allows it then.
#[cfg(windows)]
fn bring_forward() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};
    // SAFETY: plain calls on this thread's own window handle
    unsafe {
        let own = GetActiveWindow();
        if !own.is_null() && GetForegroundWindow() != own {
            SetForegroundWindow(own);
        }
    }
}

#[cfg(not(windows))]
fn bring_forward() {}
