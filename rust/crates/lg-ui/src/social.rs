//! The Social tab: Chat (the chat log with its channels) and Discord (greyed out under a notice, as in the Java app:
//! under construction).

use crate::jtext;
use crate::profile::Ctx;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, small, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::chat::Channel;

const CHANNELS: [Channel; 4] = [Channel::Guild, Channel::Party, Channel::Pm, Channel::Public];

fn channel_color(c: Channel) -> Color32 {
    match c {
        Channel::Guild => fixed::BLUE,
        Channel::Party => fixed::GREEN,
        Channel::Pm => fixed::GOLD,
        Channel::Public => fixed::STONE,
        Channel::System => fixed::RED,
    }
}

#[derive(Default)]
pub struct SocialView {
    pub page: usize,
    /// Discord: a webhook being added (its name and URL as typed, and what is wrong with them); `editing`: which saved
    /// one is being changed instead.
    adding: bool,
    editing: Option<usize>,
    draft_name: String,
    draft_url: String,
    draft_error: String,
}

/// Java `PixelCheckBoxIcon`: a square, gold with a darker core when ticked.
pub fn pixel_check(painter: &egui::Painter, p: &Palette, at: egui::Pos2, on: bool) -> Rect {
    let s = 19.0;
    let r = Rect::from_min_size(at, vec2(s, s));
    painter.rect_filled(r, 0.0, if on { p.gold } else { p.header });
    if on {
        painter.rect_filled(r.shrink(4.0), 0.0, p.gold_dark);
    }
    painter.rect_stroke(r, 0.0, Stroke::new(1.0, if on { p.gold_dark } else { p.line }), StrokeKind::Inside);
    r
}

impl SocialView {
    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx) {
        let p = *c.p;
        let all = ui.max_rect().shrink(8.0);
        if let Some(i) = widgets::segmented(ui, &p, pos2(all.left() + 7.0, all.top()), 36.0, &["Chat", "Discord"], self.page, false, &[]) {
            self.page = i;
        }
        let body = Rect::from_min_max(pos2(all.left(), all.top() + 36.0 + 8.0), all.max);
        let (mut slid, body) = widgets::section_slide(ui, &p, self.page, true, body);
        let ui = &mut slid;
        match self.page {
            0 => chat(ui, c, body.shrink(8.0)),
            _ => self.discord(ui, c, body.shrink(8.0)),
        }
    }
}

/// The chat log and the channels beside it (Java `ChatLogPanel`).
fn chat(ui: &mut Ui, c: &mut Ctx, r: Rect) {
    let p = *c.p;
    let app = c.app;
    let props = c.props;
    let asks = &mut *c.asks;
    let painter = ui.painter().clone();
    let f = text(18.0);
    let side_w = 216.0;
    let log = Rect::from_min_max(r.min, pos2(r.right() - side_w - 8.0, r.bottom()));
    let side = Rect::from_min_max(pos2(log.right() + 8.0, r.top()), r.max);
    let shown = |ch: Channel| ch == Channel::System || props.get(&format!("chatShow{}", ch.label())) != Some("false");
    widgets::section(
        ui,
        &p,
        log,
        "Chat Log",
        fixed::BLUE,
        |_, _| {},
        |ui, b| {
            let inner = b.shrink(6.0);
            ui.painter().rect_filled(inner, 0.0, p.paper);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            let row_h = jtext::height(&painter, &f) + 8.0;
            let lines: Vec<&lg_app::chat::Line> = app.chat.lines.iter().filter(|l| shown(l.channel)).collect();
            egui::ScrollArea::vertical().id_salt("chat").stick_to_bottom(true).show_rows(&mut child, row_h, lines.len(), |ui, range| {
                let top = ui.cursor().min;
                let w = ui.available_width();
                let painter = ui.painter();
                for i in range.clone() {
                    let l = lines[i];
                    let y = top.y + (i - range.start) as f32 * row_h;
                    let rr = Rect::from_min_size(pos2(top.x, y), vec2(w, row_h));
                    painter.rect_filled(rr, 0.0, if i % 2 == 1 { p.header } else { p.paper });
                    let cy = rr.center().y;
                    jtext::draw(painter, pos2(rr.left() + 10.0, cy), Align2::LEFT_CENTER, &l.time, &text(16.0), fixed::MUTED);
                    jtext::draw(
                        painter,
                        pos2(rr.left() + 80.0 + 10.0, cy),
                        Align2::LEFT_CENTER,
                        &l.channel.label().to_uppercase(),
                        &small(),
                        channel_color(l.channel),
                    );
                    let mx = rr.left() + 160.0 + 10.0;
                    let clip = painter.with_clip_rect(
                        Rect::from_min_max(pos2(mx, rr.top()), pos2(rr.right() - 10.0, rr.bottom())).intersect(painter.clip_rect()),
                    );
                    if l.name.is_empty() {
                        jtext::draw(&clip, pos2(mx, cy), Align2::LEFT_CENTER, &l.text, &f, p.ink);
                    } else {
                        let nr = jtext::draw_bold(&clip, pos2(mx, cy), Align2::LEFT_CENTER, &l.name, &f, p.ink);
                        jtext::draw(&clip, pos2(nr.right(), cy), Align2::LEFT_CENTER, &format!(": {}", l.text), &f, p.ink);
                    }
                    // the whole line on hover (Java `Line.toString`), for those cut at the edge
                    let full = if l.name.is_empty() { l.text.clone() } else { format!("{}: {}", l.name, l.text) };
                    let mr = Rect::from_min_max(pos2(mx, rr.top()), pos2(rr.right() - 10.0, rr.bottom()));
                    widgets::tip(ui, mr, ("chat-line", i), &full);
                }
                ui.allocate_exact_size(vec2(w, (range.end - range.start) as f32 * row_h), Sense::hover());
            });
        },
    );
    widgets::section(
        ui,
        &p,
        side,
        "Channels",
        fixed::PURPLE,
        |_, _| {},
        |ui, b| {
            let painter = ui.painter();
            let x = b.left() - 1.0 + 12.0;
            let mut y = b.top() - 1.0 + 10.0;
            jtext::draw(painter, pos2(x, y), Align2::LEFT_TOP, "Show channels:", &f, p.ink);
            y += jtext::height(painter, &f) + 8.0;
            let bw = jtext::width(painter, "CLEAR CHAT", &small()) + 32.0;
            if crate::inventory::button(ui, &p, Rect::from_min_size(pos2(x, y), vec2(bw, 36.0)), "Clear chat", true, "clear-chat") {
                asks.push(crate::window::Ask::ClearChat);
            }
            y += 36.0 + 12.0;
            let w = b.right() + 1.0 - 12.0 - x;
            for ch in CHANNELS {
                let rr = Rect::from_min_size(pos2(x, y), vec2(w, 42.0));
                painter.rect(rr, 0.0, p.header, Stroke::new(1.0, p.line), StrokeKind::Inside);
                let cb = pixel_check(painter, &p, pos2(rr.left() + 12.0, rr.center().y - 9.5), shown(ch));
                let sq = Rect::from_min_size(pos2(cb.right() + 12.0, rr.center().y - 4.0), vec2(8.0, 8.0));
                painter.rect_filled(sq, 0.0, channel_color(ch));
                jtext::draw(
                    painter,
                    pos2(sq.right() + 10.0, rr.center().y),
                    Align2::LEFT_CENTER,
                    &ch.label().to_uppercase(),
                    &crate::theme::head(17.0),
                    p.ink,
                );
                if ui.interact(rr, ui.scope_id().with(("channel", ch.label())), Sense::click()).clicked() {
                    asks.push(crate::window::Ask::Set(format!("chatShow{}", ch.label()), (!shown(ch)).to_string()));
                }
                y += 42.0 + 6.0;
            }
        },
    );
}

/// How a webhook's URL is shown: its start and its number, the secret part hidden.
pub(crate) fn masked(url: &str) -> String {
    let parts: Vec<&str> = url.trim().trim_end_matches('/').rsplitn(3, '/').collect();
    match parts.as_slice() {
        [_, id, rest] => format!("{rest}/{id}/\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}"),
        _ => url.to_string(),
    }
}

impl SocialView {
    /// The Discord page (Java `DiscordPanel`): the webhooks loot cards are posted to (each checked: its name in
    /// Discord, or what is wrong), one added by name and URL, one removed (asked first), and a test post. Nothing is
    /// posted by itself: the Share this bag overlay posts a bag when clicked.
    fn discord(&mut self, ui: &mut Ui, c: &mut Ctx, r: Rect) {
        use crate::discord_state::{self as ds, Check, Post};
        use crate::window::{Ask, DiscordAsk};
        let p = *c.p;
        let now = c.now;
        let hooks = lg_app::discord::hooks(c.props);
        // the guild's, set by your server's admins (posted to as well; not changed here)
        let guild: Vec<lg_app::discord::Hook> = c
            .app
            .server
            .guild_settings
            .discord_webhooks
            .iter()
            .filter(|g| !hooks.iter().any(|h| h.url.trim() == g.url.trim()))
            .cloned()
            .collect();
        let asks = &mut *c.asks;
        // each webhook checked once (its name in Discord, or that it does not work)
        for h in hooks.iter().chain(&guild) {
            if ds::check(&h.url).is_none() && lg_app::discord::is_webhook_url(&h.url) {
                ds::set_check(&h.url, Check::Checking);
                asks.push(Ask::Discord(DiscordAsk::Check(h.url.clone())));
            }
        }
        let mut add = false;
        let mut test = false;
        let mut remove: Option<usize> = None;
        let mut edit: Option<usize> = None;
        let mut save = false;
        let mut cancel = false;
        let adding = self.adding;
        crate::guide::mark(ui, "social.webhooks", r);
        let (name, url, error) = (&mut self.draft_name, &mut self.draft_url, &mut self.draft_error);
        widgets::section(
            ui,
            &p,
            r,
            "Webhooks",
            fixed::PURPLE,
            |ui, head| {
                let painter = ui.painter();
                let aw = jtext::width(painter, "+ ADD WEBHOOK", &small()) + 32.0;
                let ar = Rect::from_min_size(pos2(head.right() - aw, head.top()), vec2(aw, head.height()));
                add = crate::inventory::button(ui, &p, ar, "+ Add webhook", false, "add-hook") && !adding;
                let tw = jtext::width(painter, "SEND TEST LOOT", &small()) + 32.0;
                let tr = Rect::from_min_size(pos2(ar.left() - 6.0 - tw, head.top()), vec2(tw, head.height()));
                test = crate::inventory::button(ui, &p, tr, "Send test loot", false, "test-loot");
                crate::guide::mark(ui, "social.test", tr);
                // how the test went
                let (t, col) = match ds::test() {
                    Post::Sending(_) => ("Sending...".to_string(), p.ink_muted),
                    Post::Sent { at, .. } if now - at < 8_000 => ("Test loot posted".to_string(), Color32::from_rgb(0x4C, 0xAF, 0x50)),
                    Post::Failed { at, why, .. } if now - at < 15_000 => (why, fixed::RED),
                    _ => (String::new(), p.ink_muted),
                };
                if !t.is_empty() {
                    jtext::draw(ui.painter(), pos2(tr.left() - 12.0, head.center().y), Align2::RIGHT_CENTER, &t, &text(17.0), col);
                }
            },
            |ui, b| {
                let painter = ui.painter().clone();
                let f = text(18.0);
                let fh = jtext::height(&painter, &f);
                let x = b.left() - 1.0 + 12.0;
                let w = b.right() + 1.0 - 12.0 - x;
                let mut y = b.top() - 1.0 + 10.0;
                for line in [
                    "Nothing is posted by itself. Switch on the Share this bag overlay (Battles > Overlay): when a bag with a UT, ST or top-tier item, an essence, a set token or an engraving drops for you, it shows the bag, and a click posts it as a loot card to every webhook below. In a dungeon, and after you leave it, it offers all its loot so far on one card; Battles has a Share button on each dungeon's loot too.",
                    "In Discord: Edit Channel -> Integrations -> Webhooks -> New Webhook -> Copy Webhook URL, then add it here. A name is optional, to tell your webhooks apart.",
                ] {
                    for l in widgets::wrap(&painter, line, &f, w) {
                        jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, &l, &f, p.ink);
                        y += fh;
                    }
                    y += 4.0;
                }
                y += 8.0;
                // the webhooks saved, then the guild's (no Remove: the server's admins set them)
                for (k, (h, own)) in hooks.iter().map(|h| (h, true)).chain(guild.iter().map(|h| (h, false))).enumerate() {
                    if !own && k == hooks.len() {
                        y += 4.0;
                        jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, "Your guild's, set by your server's admins:", &f, p.ink_muted);
                        y += fh + 6.0;
                    }
                    let row = Rect::from_min_size(pos2(x, y), vec2(w, 56.0));
                    painter.rect(row, 0.0, p.paper, Stroke::new(1.0, p.line), StrokeKind::Inside);
                    let check = ds::check(&h.url);
                    let title = if !h.name.trim().is_empty() {
                        h.name.trim().to_string()
                    } else if let Some(Check::Connected(n)) = &check {
                        n.clone()
                    } else {
                        "Discord webhook".to_string()
                    };
                    jtext::draw_bold(&painter, pos2(row.left() + 12.0, row.top() + 7.0), Align2::LEFT_TOP, &title, &f, p.ink);
                    jtext::draw(
                        &painter,
                        pos2(row.left() + 12.0, row.top() + 7.0 + fh),
                        Align2::LEFT_TOP,
                        &masked(&h.url),
                        &text(15.0),
                        p.ink_muted,
                    );
                    let (state, col) = match &check {
                        _ if !lg_app::discord::is_webhook_url(&h.url) => ("Not a Discord webhook URL".to_string(), fixed::RED),
                        Some(Check::Connected(n)) => (format!("Connected: {n}"), Color32::from_rgb(0x4C, 0xAF, 0x50)),
                        Some(Check::Failed(e)) => (e.clone(), fixed::RED),
                        _ => ("Checking...".to_string(), p.ink_muted),
                    };
                    // Remove and Edit (your own only), and Copy: the URL to the clipboard
                    let rw = jtext::width(&painter, "REMOVE", &small()) + 32.0;
                    let rr = Rect::from_min_size(pos2(row.right() - 10.0 - rw, row.center().y - 16.0), vec2(rw, 32.0));
                    if own && crate::inventory::button(ui, &p, rr, "Remove", true, &format!("hook-remove-{k}")) {
                        remove = Some(k);
                    }
                    let ew = jtext::width(&painter, "EDIT", &small()) + 32.0;
                    let er = Rect::from_min_size(pos2(rr.left() - 6.0 - ew, rr.top()), vec2(ew, 32.0));
                    if own && crate::inventory::button(ui, &p, er, "Edit", false, &format!("hook-edit-{k}")) {
                        edit = Some(k);
                    }
                    let rr = if own { er } else { rr.translate(vec2(rr.width() + 6.0, 0.0)) };
                    let cw = jtext::width(&painter, "COPY", &small()) + 32.0;
                    let cr = Rect::from_min_size(pos2(rr.left() - 6.0 - cw, rr.top()), vec2(cw, 32.0));
                    if crate::inventory::button(ui, &p, cr, "Copy", false, &format!("hook-copy-{k}")) {
                        ui.ctx().copy_text(h.url.trim().to_string());
                        ui.data_mut(|d| d.insert_temp(egui::Id::unique("lg-hook-copied"), (h.url.clone(), now)));
                    }
                    let copied = ui
                        .data(|d| d.get_temp::<(String, i64)>(egui::Id::unique("lg-hook-copied")))
                        .is_some_and(|(u, at)| u == h.url && now - at < 3_000);
                    let (state, col) = if copied { ("URL copied".to_string(), Color32::from_rgb(0x4C, 0xAF, 0x50)) } else { (state, col) };
                    jtext::draw(&painter, pos2(cr.left() - 14.0, row.center().y), Align2::RIGHT_CENTER, &state, &text(17.0), col);
                    y += 56.0 + 6.0;
                }
                if hooks.is_empty() && guild.is_empty() && !adding {
                    jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, "No webhook yet.", &f, p.ink_muted);
                    y += fh + 10.0;
                }
                // a webhook being added: its name and URL, saved or not
                if adding {
                    let nw = 220.0;
                    let bw = 110.0;
                    let nr = Rect::from_min_size(pos2(x, y), vec2(nw, 36.0));
                    widgets::search_field(ui, &p, nr, name, "Name (optional)", "hook-name");
                    let ur = Rect::from_min_max(pos2(nr.right() + 8.0, y), pos2(x + w - 2.0 * (bw + 8.0), y + 36.0));
                    widgets::search_field(ui, &p, ur, url, "https://discord.com/api/webhooks/...", "hook-url");
                    save = crate::inventory::button(
                        ui,
                        &p,
                        Rect::from_min_size(pos2(ur.right() + 8.0, y), vec2(bw, 36.0)),
                        "Save",
                        false,
                        "hook-save",
                    );
                    cancel = crate::inventory::button(
                        ui,
                        &p,
                        Rect::from_min_size(pos2(ur.right() + 16.0 + bw, y), vec2(bw, 36.0)),
                        "Cancel",
                        false,
                        "hook-cancel",
                    );
                    y += 36.0 + 6.0;
                    if !error.is_empty() {
                        jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, error, &text(17.0), fixed::RED);
                    }
                }
            },
        );
        if let Some(k) = edit {
            self.adding = true;
            self.editing = Some(k);
            self.draft_name = hooks[k].name.clone();
            self.draft_url = hooks[k].url.clone();
            self.draft_error.clear();
        }
        if add {
            self.adding = true;
            self.editing = None;
            self.draft_name.clear();
            self.draft_url.clear();
            self.draft_error.clear();
        }
        if cancel {
            self.adding = false;
            self.editing = None;
        }
        if save {
            let u = self.draft_url.trim().to_string();
            if !lg_app::discord::is_webhook_url(&u) {
                self.draft_error = "That is not a Discord webhook URL (it starts with https://discord.com/api/webhooks/).".into();
            } else if hooks.iter().enumerate().any(|(k, h)| Some(k) != self.editing && h.url.trim() == u) {
                self.draft_error = "That webhook is saved already.".into();
            } else {
                let mut all = hooks.clone();
                let hook = lg_app::discord::Hook { url: u, name: self.draft_name.trim().to_string() };
                match self.editing.filter(|k| *k < all.len()) {
                    Some(k) => all[k] = hook,
                    None => all.push(hook),
                }
                self.editing = None;
                asks.push(Ask::Set(lg_app::discord::KEY.into(), lg_app::discord::hooks_value(&all)));
                self.adding = false;
            }
        }
        if test {
            asks.push(Ask::Discord(DiscordAsk::Test));
        }
        if let Some(k) = remove {
            let mut left = hooks.clone();
            let gone = left.remove(k);
            let what = if gone.name.trim().is_empty() { "this webhook".to_string() } else { format!("\"{}\"", gone.name.trim()) };
            asks.push(Ask::Confirm {
                title: "Remove webhook".into(),
                text: format!("Remove {what}? Loot is no longer posted to it.\nThis cannot be undone."),
                yes: "Remove".into(),
                no: "Cancel".into(),
                then: Box::new(Ask::Set(lg_app::discord::KEY.into(), lg_app::discord::hooks_value(&left))),
            });
        }
    }
}
