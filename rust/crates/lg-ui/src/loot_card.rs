//! A bag's loot as a picture for Discord (Java `LootCard`): a dark card with a strip in the bag's colour, the bag, a
//! headline, whose and where; then one panel per item with its icon, name, kind and enchantments. Drawn here on the
//! CPU (the app's own fonts), so it needs no window: the overlay's button can post it while the game is in front.

use crate::icons::{Icons, outlined};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use lg_gamedata::GameData;
use lg_gamedata::sprites::Image;

const WIDTH: u32 = 680;
const PAD: i32 = 24;
const HEAD_H: i32 = 128;
const ROW_H: i32 = 108;
const ROW_GAP: i32 = 10;
const ICON_BOX: i32 = 88;
const ICON: u32 = 72;
const BAG_ICON: u32 = 72;

type Rgb = [u8; 3];
const BG: Rgb = [0x18, 0x18, 0x1B];
const PANEL: Rgb = [0x23, 0x23, 0x29];
const ICON_BG: Rgb = [0x1C, 0x1C, 0x20];
const WHITE: Rgb = [0xF4, 0xF4, 0xF5];
const GRAY: Rgb = [0x9C, 0xA3, 0xAF];
const RULE: Rgb = [0x3F, 0x3F, 0x46];
const UT: Rgb = [0xC0, 0x84, 0xFC];
const ST: Rgb = [0xFB, 0x92, 0x3C];
const ENCHANT: Rgb = [0x7D, 0xD3, 0xFC];

/// What a card shows: its headline, the line under it, the small line under that, the bag (its object type) and the
/// items (id and enchantment code).
pub struct Card {
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub bag: i32,
    pub items: Vec<(i32, String)>,
}

fn count(n: usize) -> String {
    format!("{n} item{}", if n == 1 { "" } else { "s" })
}

/// A bag that dropped for you: its collectible items (all it held when none is).
pub fn of_bag(data: &GameData, b: &lg_app::discord::ShareBag) -> Card {
    let all: Vec<(i32, String)> = b
        .items
        .iter()
        .enumerate()
        .filter(|(_, id)| **id > 0)
        .map(|(i, id)| (*id, b.enchants.get(i).cloned().unwrap_or_default()))
        .collect();
    let tops: Vec<(i32, String)> =
        all.iter().filter(|(id, _)| data.items.item(*id).is_some_and(|it| it.is_collectible())).cloned().collect();
    let items = if tops.is_empty() { all } else { tops };
    let colour = b.colour();
    let who = if b.who.is_empty() { "Someone".to_string() } else { b.who.clone() };
    let article = if colour.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
    Card {
        title: format!("{} BAG DROP", colour.to_uppercase()),
        subtitle: format!("{who} got {article} {} bag", colour.to_lowercase()),
        meta: format!("{}  ·  {}", if b.map.is_empty() { "Somewhere" } else { &b.map }, count(items.len())),
        bag: b.bag,
        items,
    }
}

/// A sample white bag (the Discord page's "Send test loot"): up to four collectible items picked by `seed`.
pub fn test(data: &GameData, seed: u64) -> Card {
    let pool = &data.items.collectible;
    let mut items = Vec::new();
    let mut s = seed | 1;
    for _ in 0..pool.len().min(4) {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let id = pool[(s % pool.len() as u64) as usize];
        if !items.iter().any(|(i, _)| *i == id) {
            items.push((id, String::new()));
        }
    }
    Card {
        title: "TEST  ·  WHITE BAG".into(),
        subtitle: "A white bag dropped".into(),
        meta: format!("Loot Gobbler test  ·  {}", count(items.len())),
        bag: 1292,
        items,
    }
}

struct Canvas {
    w: u32,
    h: u32,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: u32, h: u32, bg: Rgb) -> Canvas {
        let px = (0..w * h).flat_map(|_| [bg[0], bg[1], bg[2], 255]).collect();
        Canvas { w, h, px }
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        let a = a.min(1.0);
        for k in 0..3 {
            self.px[i + k] = (f32::from(self.px[i + k]) * (1.0 - a) + f32::from(c[k]) * a).round() as u8;
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, 1.0);
            }
        }
    }

    /// A sprite with its own alpha, its top left at `x`, `y`.
    fn image(&mut self, im: &Image, x: i32, y: i32) {
        for yy in 0..im.h {
            for xx in 0..im.w {
                let i = ((yy * im.w + xx) * 4) as usize;
                let a = f32::from(im.rgba[i + 3]) / 255.0;
                self.blend(x + xx as i32, y + yy as i32, [im.rgba[i], im.rgba[i + 1], im.rgba[i + 2]], a);
            }
        }
    }

    fn png(&self) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let img = image::RgbaImage::from_raw(self.w, self.h, self.px.clone()).expect("size");
        let _ = img.write_to(&mut out, image::ImageFormat::Png);
        out.into_inner()
    }
}

/// How wide a line is at a size.
fn width(font: &FontRef, px: f32, s: &str) -> f32 {
    let sf = font.as_scaled(PxScale::from(px));
    let mut w = 0.0;
    let mut last = None;
    for c in s.chars() {
        let g = sf.glyph_id(c);
        if let Some(l) = last {
            w += sf.kern(l, g);
        }
        w += sf.h_advance(g);
        last = Some(g);
    }
    w
}

/// A line of text, its top at `y`.
fn text(cv: &mut Canvas, font: &FontRef, px: f32, x: f32, y: f32, s: &str, c: Rgb) {
    let sf = font.as_scaled(PxScale::from(px));
    let base = y + sf.ascent();
    let mut caret = x;
    let mut last = None;
    for ch in s.chars() {
        let id = sf.glyph_id(ch);
        if let Some(l) = last {
            caret += sf.kern(l, id);
        }
        let g = id.with_scale_and_position(PxScale::from(px), point(caret, base));
        caret += sf.h_advance(id);
        last = Some(id);
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|gx, gy, cov| cv.blend(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, c, cov));
        }
    }
}

/// Words to lines no wider than `w`, at most `max` (the last one cut with "...").
fn wrap(font: &FontRef, px: f32, s: &str, w: f32, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if width(font, px, &next) > w && !line.is_empty() {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > max {
        lines.truncate(max);
        if let Some(l) = lines.last_mut() {
            while !l.is_empty() && width(font, px, &format!("{l}...")) > w {
                l.pop();
            }
            l.push_str("...");
        }
    }
    lines
}

/// The card as a PNG.
pub fn png(icons: &mut Icons, data: &GameData, card: &Card) -> Vec<u8> {
    let head = FontRef::try_from_slice(include_bytes!("../../../assets/fonts/Jersey10-Regular.ttf")).expect("font");
    let body = FontRef::try_from_slice(include_bytes!("../../../assets/fonts/Jersey15-Regular.ttf")).expect("font");
    let n = card.items.len() as i32;
    let h = HEAD_H + n * (ROW_H + ROW_GAP) + PAD - if n > 0 { ROW_GAP } else { 0 };
    let mut cv = Canvas::new(WIDTH, h as u32, BG);
    let accent: Rgb = if matches!(card.bag, 1292 | 1296) { WHITE } else { ST };
    cv.rect(0, 0, 6, h, accent);
    // the bag at the right of the headline
    if let Some(im) = icons.object_image(data, card.bag) {
        cv.image(&outlined(&im, BAG_ICON), WIDTH as i32 - PAD - BAG_ICON as i32, 20);
    }
    let text_w = WIDTH as f32 - 2.0 * PAD as f32 - BAG_ICON as f32 - 12.0;
    text(&mut cv, &head, 44.0, PAD as f32, 14.0, &card.title, accent);
    let sub = wrap(&body, 28.0, &card.subtitle, text_w, 1).concat();
    text(&mut cv, &body, 28.0, PAD as f32, 58.0, &sub, WHITE);
    text(&mut cv, &body, 22.0, PAD as f32, 88.0, &card.meta, GRAY);
    cv.rect(PAD - 6, HEAD_H - 12, WIDTH as i32 - 2 * PAD + 6, 1, RULE);
    for (k, (id, code)) in card.items.iter().enumerate() {
        let y = HEAD_H + k as i32 * (ROW_H + ROW_GAP);
        let x = PAD;
        cv.rect(x, y, WIDTH as i32 - 2 * PAD, ROW_H, PANEL);
        let bx = x + (ROW_H - ICON_BOX) / 2;
        let by = y + (ROW_H - ICON_BOX) / 2;
        cv.rect(bx, by, ICON_BOX, ICON_BOX, ICON_BG);
        if let Some(im) = icons.object_image(data, *id) {
            let o = outlined(&im, ICON);
            cv.image(&o, bx + (ICON_BOX - o.w as i32) / 2, by + (ICON_BOX - o.h as i32) / 2);
        }
        let item = data.items.item(*id);
        let tx = (bx + ICON_BOX + 16) as f32;
        let tw = (x + WIDTH as i32 - 2 * PAD) as f32 - tx - 12.0;
        let name = item.map_or(format!("Item {id}"), |i| i.name.clone());
        let name = wrap(&head, 32.0, &name, tw, 1).concat();
        text(&mut cv, &head, 32.0, tx, (y + 10) as f32, &name, WHITE);
        // its kind: UT or ST, and what it is
        let (tag, tag_c) = match item {
            Some(i) if i.labels.contains("ST") => ("ST", ST),
            Some(i) if i.labels.contains("UT") => ("UT", UT),
            _ => ("", GRAY),
        };
        let kind = item.map_or("", |i| i.slot_name());
        let mut lx = tx;
        if !tag.is_empty() {
            text(&mut cv, &body, 22.0, lx, (y + 44) as f32, tag, tag_c);
            lx += width(&body, 22.0, tag) + 10.0;
        }
        text(&mut cv, &body, 22.0, lx, (y + 44) as f32, kind, GRAY);
        // its enchantments, by name
        let names: Vec<String> = lg_gamedata::enchants::enchant_ids(Some(code.as_str()).filter(|c| !c.is_empty()))
            .iter()
            .filter_map(|e| i16::try_from(*e).ok().and_then(|e| data.enchants.get(&e)).and_then(|e| e.name.clone()))
            .collect();
        let line = if names.is_empty() {
            item.map_or(String::new(), |i| i.description.clone())
        } else {
            format!("Enchanted: {}", names.join(", "))
        };
        let c = if names.is_empty() { GRAY } else { ENCHANT };
        for (j, l) in wrap(&body, 20.0, &line, tw, 1).iter().enumerate() {
            text(&mut cv, &body, 20.0, tx, (y + 72 + 20 * j as i32) as f32, l, c);
        }
    }
    cv.png()
}
