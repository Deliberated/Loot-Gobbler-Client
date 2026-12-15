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
const WHITE: Rgb = [0xF4, 0xF4, 0xF5];
const GRAY: Rgb = [0x9C, 0xA3, 0xAF];
const RULE: Rgb = [0x3F, 0x3F, 0x46];
const DIM: Rgb = [0x71, 0x71, 0x7A];
const UT: Rgb = [0xC0, 0x84, 0xFC];
const ST: Rgb = [0xFB, 0x92, 0x3C];

/// What a card shows: its headline, the line under it, the small line under that, the bag (its object type) and the
/// items.
pub struct Card {
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub bag: i32,
    pub items: Vec<CardItem>,
}

/// An item on a card: its id, its rarity (by its enchantments: 0 Common .. 4 Divine; none for one that can never be
/// enchanted) and its enchantments' names.
pub struct CardItem {
    pub id: i32,
    pub rarity: Option<usize>,
    pub enchants: Vec<String>,
}

const RARITY: [&str; 5] = ["Common", "Uncommon", "Rare", "Legendary", "Divine"];
const RARITY_C: [Rgb; 5] = [[0x9C, 0xA3, 0xAF], [0x4C, 0xD1, 0x5A], [0x3F, 0xB6, 0xF2], [0xB0, 0x5C, 0xF0], [0xF2, 0xC2, 0x32]];
const SHINY: Rgb = [0xF9, 0xA8, 0xD4];
const MIST: Rgb = [0xF2, 0xDC, 0xA0];
const SPARKLE: Rgb = [0xFF, 0xD8, 0x5A];

fn count(n: usize) -> String {
    format!("{n} item{}", if n == 1 { "" } else { "s" })
}

/// The item with its enchantment code as it dropped.
fn card_item(data: &GameData, id: i32, code: &str) -> CardItem {
    let code = Some(code).filter(|c| !c.is_empty() && *c != "AAIE_f_9__3__f8=");
    // the enchantments it has (an empty slot, -1, counts for nothing)
    let ids: Vec<i32> = lg_gamedata::enchants::enchant_ids(code).into_iter().filter(|e| *e >= 0).collect();
    let enchants =
        ids.iter().filter_map(|e| i16::try_from(*e).ok().and_then(|e| data.enchants.get(&e)).and_then(|e| e.name.clone())).collect();
    let can = data.items.item(id).is_some_and(|i| i.enchant_slots.is_some());
    CardItem { id, rarity: can.then(|| ids.len().min(4)), enchants }
}

/// "<who> got a white bag".
fn the_bag(colour: &str, who: &str) -> String {
    let who = if who.is_empty() { "Someone" } else { who };
    let article = if colour.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
    format!("{who} got {article} {} bag", colour.to_lowercase())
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
    let items: Vec<CardItem> = if tops.is_empty() { all } else { tops }.iter().map(|(id, code)| card_item(data, *id, code)).collect();
    let colour = b.colour();
    Card {
        title: format!("{} BAG DROP", colour.to_uppercase()),
        subtitle: the_bag(colour, &b.who),
        meta: format!("{}  ·  {}", if b.map.is_empty() { "Somewhere" } else { &b.map }, count(items.len())),
        bag: b.bag,
        items,
    }
}

/// A sample bag (the Discord page's "Send test loot"), as yours (`who`) from where you were (`place`); by turns (`n`)
/// a white bag of four, an orange bag of one, and a white bag of one shiny item; the items and their rarities
/// picked by `seed`.
pub fn test(data: &GameData, seed: u64, n: usize, who: &str, place: &str) -> Card {
    let mut s = seed | 1;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s as usize
    };
    let item = |id: i32| data.items.item(id);
    let pool: Vec<i32> = data.items.collectible.iter().copied().filter(|id| item(*id).is_some_and(|i| i.slot_type != 10)).collect();
    let of = |f: &dyn Fn(&lg_gamedata::items::Item) -> bool| -> Vec<i32> {
        pool.iter().copied().filter(|id| item(*id).is_some_and(f)).collect()
    };
    let (bag, ids): (i32, Vec<i32>) = match n % 3 {
        0 => (1292, (0..4).filter_map(|_| pool.get(next() % pool.len().max(1)).copied()).collect()),
        1 => {
            let st = of(&|i| i.is_st() || i.labels.contains("TAB_ST"));
            (1295, st.get(next() % st.len().max(1)).copied().into_iter().collect())
        }
        _ => {
            let shiny = of(&|i| i.is_shiny());
            (1292, shiny.get(next() % shiny.len().max(1)).copied().into_iter().collect())
        }
    };
    let names: Vec<String> = data.enchants.values().filter_map(|e| e.name.clone()).collect();
    let mut items: Vec<CardItem> = Vec::new();
    for id in ids {
        if items.iter().any(|i| i.id == id) {
            continue;
        }
        let slots = item(id).is_some_and(|i| i.enchant_slots.is_some());
        let k = if slots { next() % 5 } else { 0 };
        let enchants = (0..k).filter_map(|_| names.get(next() % names.len().max(1)).cloned()).collect();
        items.push(CardItem { id, rarity: slots.then_some(k), enchants });
    }
    let colour = if bag == 1292 { "White" } else { "Orange" };
    Card {
        title: format!("TEST  ·  {} BAG", colour.to_uppercase()),
        subtitle: the_bag(colour, who),
        meta: format!("{}  ·  {}", if place.is_empty() { "Somewhere" } else { place }, count(items.len())),
        bag,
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

/// A glowing four-pointed star at `x`, `y`, `r` across from its middle: thin arms thinning out to their tips, a soft
/// halo, white at the heart turning golden outward.
fn star(cv: &mut Canvas, x: f32, y: f32, r: f32) {
    let (x0, y0) = ((x - r).floor() as i32, (y - r).floor() as i32);
    for py in y0..=(y + r).ceil() as i32 {
        for px in x0..=(x + r).ceil() as i32 {
            let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
            let d = (dx * dx + dy * dy).sqrt();
            if d > r {
                continue;
            }
            let arms = 1.4 * (1.0 - d / r).powf(0.8) * (1.6 / (1.6 + (dx * dy).abs()));
            let halo = 0.45 * (-(d * d) / (2.0 * (r * 0.16).powi(2))).exp();
            let a = (arms + halo).min(1.0);
            let k = (d / r * 2.2).min(1.0);
            let c = [
                (255.0 + (f32::from(SPARKLE[0]) - 255.0) * k) as u8,
                (255.0 + (f32::from(SPARKLE[1]) - 255.0) * k) as u8,
                (255.0 + (f32::from(SPARKLE[2]) - 255.0) * k) as u8,
            ];
            cv.blend(px, py, c, a);
        }
    }
}

/// A rarity's stone (1 Uncommon .. 4 Divine), twice its size.
fn stone(rarity: usize) -> Option<Image> {
    let bytes: &[u8] = match rarity {
        1 => include_bytes!("../../../assets/rarity/uncommon.png"),
        2 => include_bytes!("../../../assets/rarity/rare.png"),
        3 => include_bytes!("../../../assets/rarity/legendary.png"),
        4.. => include_bytes!("../../../assets/rarity/divine.png"),
        _ => return None,
    };
    let im = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = (im.width() * 2, im.height() * 2);
    let big = image::imageops::resize(&im, w, h, image::imageops::FilterType::Nearest);
    Some(Image { w, h, rgba: big.into_raw() })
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
    for (k, it) in card.items.iter().enumerate() {
        let id = it.id;
        let y = HEAD_H + k as i32 * (ROW_H + ROW_GAP);
        let x = PAD;
        cv.rect(x, y, WIDTH as i32 - 2 * PAD, ROW_H, PANEL);
        let bx = x + (ROW_H - ICON_BOX) / 2;
        let by = y + (ROW_H - ICON_BOX) / 2;
        let shiny = data.items.item(id).is_some_and(|i| i.is_shiny());
        // a shiny one glows, as in the game: a faint warm tint in the box and a wide, soft bloom of light around each
        // of its stars (behind the item)
        const STARS: [(f32, f32, f32); 4] = [(0.16, 0.15, 19.0), (0.85, 0.12, 10.0), (0.92, 0.48, 7.0), (0.85, 0.85, 20.0)];
        if shiny {
            let b = ICON_BOX as f32;
            let (cx, cy, half) = (bx as f32 + b / 2.0, by as f32 + b / 2.0, b / 2.0);
            for yy in (by - 24).max(y)..(by + ICON_BOX + 24).min(y + ROW_H) {
                for xx in (bx - 24).max(x)..bx + ICON_BOX + 24 {
                    let (px, py) = (xx as f32 + 0.5, yy as f32 + 0.5);
                    let d = (((px - cx) / half).powi(2) + ((py - cy) / half).powi(2)).sqrt();
                    let mut a: f32 = 0.10 * (1.0 - d * 0.75).max(0.0).powi(2);
                    for (sx, sy, r) in STARS {
                        let (dx, dy) = (px - (bx as f32 + b * sx), py - (by as f32 + b * sy));
                        let sigma = r * 1.1;
                        a += 0.36 * (-(dx * dx + dy * dy) / (2.0 * sigma * sigma)).exp();
                    }
                    if a > 0.004 {
                        cv.blend(xx, yy, MIST, a.min(0.45));
                    }
                }
            }
        }
        if let Some(im) = icons.object_image(data, id) {
            let o = outlined(&im, ICON);
            cv.image(&o, bx + (ICON_BOX - o.w as i32) / 2, by + (ICON_BOX - o.h as i32) / 2);
        }
        // and shines: soft glowing stars, big at two corners, small at the right
        if shiny {
            let b = ICON_BOX as f32;
            for (sx, sy, r) in STARS {
                star(&mut cv, bx as f32 + b * sx, by as f32 + b * sy, r);
            }
        }
        // its rarity's stone in the box's corner, as on the app's items (Common has none)
        if let Some(stone) = it.rarity.and_then(stone) {
            cv.image(&stone, bx + ICON_BOX - 4 - stone.w as i32, by + ICON_BOX - 4 - stone.h as i32);
        }
        let item = data.items.item(id);
        let tx = (bx + ICON_BOX + 16) as f32;
        let tw = (x + WIDTH as i32 - 2 * PAD) as f32 - tx - 12.0;
        let name = item.map_or(format!("Item {id}"), |i| {
            if i.is_shiny() && !i.name.contains("Shiny") { format!("{} (Shiny)", i.name) } else { i.name.clone() }
        });
        let name = wrap(&head, 32.0, &name, tw, 1).concat();
        text(&mut cv, &head, 32.0, tx, (y + 10) as f32, &name, WHITE);
        // its kind: UT or ST (and shiny), what it is, and its rarity
        let has = |l: &str| item.is_some_and(|i| i.labels.contains(l));
        let mut parts: Vec<(String, Rgb)> = Vec::new();
        if has("ST") || has("TAB_ST") {
            parts.push(("ST".into(), ST));
        } else if has("UT") || has("TAB_UT") {
            parts.push(("UT".into(), UT));
        }
        if item.is_some_and(|i| i.is_shiny()) {
            parts.push(("SHINY".into(), SHINY));
        }
        parts.push((item.map_or("", |i| i.slot_name()).to_string(), GRAY));
        if let Some(r) = it.rarity {
            parts.push(("·".into(), DIM));
            parts.push((RARITY[r.min(4)].into(), RARITY_C[r.min(4)]));
        }
        let mut lx = tx;
        for (t, c) in &parts {
            text(&mut cv, &body, 22.0, lx, (y + 44) as f32, t, *c);
            lx += width(&body, 22.0, t) + 10.0;
        }
        // what it is about (no enchantment names: the stone tells its rarity)
        let line = item.map_or(String::new(), |i| i.description.clone());
        for (j, l) in wrap(&body, 20.0, &line, tw, 1).iter().enumerate() {
            text(&mut cv, &body, 20.0, tx, (y + 72 + 20 * j as i32) as f32, l, GRAY);
        }
    }
    cv.png()
}
