//! A bag's loot as a picture for Discord (Java `LootCard`), in the character card's look: the bag, where it dropped and
//! who got it; then, on a soft shade, each item with its name, kind, rarity and what it is about. Drawn here on the CPU (the
//! app's own fonts), so it needs no window: the overlay's button can post it while the game is in front.

use crate::icons::{Icons, outlined};
use crate::theme::Palette;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use egui::Color32;
use lg_gamedata::GameData;
use lg_gamedata::sprites::Image;

type Rgb = [u8; 3];
const UT: Rgb = [0xC0, 0x84, 0xFC];
const ST: Rgb = [0xFB, 0x92, 0x3C];
const RED: Rgb = [0xF8, 0x71, 0x71];
const CYAN: Rgb = [0x4F, 0xD8, 0xE8];

/// What a card shows: the bag (its object type) and its items, where it dropped (the dungeon's name) and whose
/// (the character's name and look: sprite, dyes), and the line posted with it.
pub struct Card {
    pub bag: i32,
    pub items: Vec<CardItem>,
    pub place: String,
    pub who: String,
    pub look: (i32, i32, i32),
    pub subtitle: String,
    /// A whole dungeon's loot instead of one bag: the bags that dropped (object type, how many); `bag` is then the
    /// highest of them.
    pub bags: Vec<(i32, u32)>,
}

/// An item on a card: its id, its rarity (by its enchantments: 0 Common .. 4 Divine; none for one that can never be
/// enchanted) and its enchantments' names.
pub struct CardItem {
    pub id: i32,
    pub rarity: Option<usize>,
    pub enchants: Vec<String>,
    /// How many of it (the same item with the same rarity, added up on a dungeon's card).
    pub count: u32,
}

const RARITY: [&str; 5] = ["Common", "Uncommon", "Rare", "Legendary", "Divine"];
const RARITY_C: [Rgb; 5] = [[0x9C, 0xA3, 0xAF], [0x4C, 0xD1, 0x5A], [0x3F, 0xB6, 0xF2], [0xB0, 0x5C, 0xF0], [0xF2, 0xC2, 0x32]];
const SHINY: Rgb = [0xF9, 0xA8, 0xD4];
const MIST: Rgb = [0xF2, 0xDC, 0xA0];
const SPARKLE: Rgb = [0xFF, 0xD8, 0x5A];

/// The item with its enchantment code as it dropped.
fn card_item(data: &GameData, id: i32, code: &str) -> CardItem {
    let code = Some(code).filter(|c| !c.is_empty() && *c != "AAIE_f_9__3__f8=");
    // the enchantments it has (an empty slot, -1, counts for nothing)
    let ids: Vec<i32> = lg_gamedata::enchants::enchant_ids(code).into_iter().filter(|e| *e >= 0).collect();
    let enchants =
        ids.iter().filter_map(|e| i16::try_from(*e).ok().and_then(|e| data.enchants.get(&e)).and_then(|e| e.name.clone())).collect();
    let can = data.items.item(id).is_some_and(|i| i.enchant_slots.is_some());
    CardItem { id, rarity: can.then(|| ids.len().min(4)), enchants, count: 1 }
}

/// "<who> got a white bag".
fn the_bag(colour: &str, who: &str) -> String {
    let who = if who.is_empty() { "Someone" } else { who };
    let article = if colour.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
    format!("{who} got {article} {} bag", colour.to_lowercase())
}

/// A bag that dropped for you: its shareable items (all it held when none is).
pub fn of_bag(data: &GameData, b: &lg_app::discord::ShareBag) -> Card {
    let all: Vec<(i32, String)> = b
        .items
        .iter()
        .enumerate()
        .filter(|(_, id)| **id > 0)
        .map(|(i, id)| (*id, b.enchants.get(i).cloned().unwrap_or_default()))
        .collect();
    let tops: Vec<(i32, String)> = all.iter().filter(|(id, _)| data.items.item(*id).is_some_and(|it| it.is_shareable())).cloned().collect();
    let items: Vec<CardItem> = if tops.is_empty() { all } else { tops }.iter().map(|(id, code)| card_item(data, *id, code)).collect();
    let colour = b.colour();
    Card { bag: b.bag, items, place: b.map.clone(), who: b.who.clone(), look: b.look, subtitle: the_bag(colour, &b.who), bags: Vec::new() }
}

/// A sample bag (the Discord page's "Send test loot"), as yours (`who`) from where you were (`place`); by turns (`n`)
/// a white bag of four, an orange bag of one, a white bag of one shiny item, a red bag of one and a cyan bag of one; the items and their rarities
/// picked by `seed`.
pub fn test(data: &GameData, seed: u64, n: usize, who: &str, look: (i32, i32, i32), place: &str) -> Card {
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
    let (bag, ids): (i32, Vec<i32>) = match n % 5 {
        0 => (1292, (0..4).filter_map(|_| pool.get(next() % pool.len().max(1)).copied()).collect()),
        1 => {
            let st = of(&|i| i.is_st() || i.labels.contains("TAB_ST"));
            (1295, st.get(next() % st.len().max(1)).copied().into_iter().collect())
        }
        3 => (1708, pool.get(next() % pool.len().max(1)).copied().into_iter().collect()),
        4 => (1289, pool.get(next() % pool.len().max(1)).copied().into_iter().collect()),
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
        items.push(CardItem { id, rarity: slots.then_some(k), enchants, count: 1 });
    }
    let colour = lg_app::discord::bag_colour(bag);
    Card { bag, items, place: place.to_string(), who: who.to_string(), look, subtitle: the_bag(colour, who), bags: Vec::new() }
}

/// One card of many items: the same item with the same rarity added up (`items`: id, rarity, enchantments' names).
fn gathered(place: &str, who: &str, look: (i32, i32, i32), bags: Vec<(i32, u32)>, items: Vec<(i32, Option<usize>, Vec<String>)>) -> Card {
    let mut out: Vec<CardItem> = Vec::new();
    for (id, rarity, enchants) in items {
        match out.iter_mut().find(|c| c.id == id && c.rarity == rarity) {
            Some(c) => c.count += 1,
            None => out.push(CardItem { id, rarity, enchants, count: 1 }),
        }
    }
    let name = if who.is_empty() { "Someone" } else { who };
    Card {
        bag: top_bag(&bags),
        items: out,
        place: place.to_string(),
        who: who.to_string(),
        look,
        subtitle: format!("{name}'s loot from {place}"),
        bags,
    }
}

/// A dungeon's shareable loot, gathered as it dropped, on one card.
pub fn of_dungeon(data: &GameData, d: &lg_app::discord::DungeonLoot) -> Card {
    let items = d
        .items
        .iter()
        .map(|(id, code)| {
            let c = card_item(data, *id, code);
            (c.id, c.rarity, c.enchants)
        })
        .collect();
    gathered(&d.map, &d.who, d.look, d.bags.clone(), items)
}

/// A dungeon visit's loot on one card: as it was gathered when it dropped (this session), else from the collection's
/// drops (the items it tracks); None without any shareable item.
pub fn of_visit(app: &lg_app::App, v: &lg_app::dungeon_visits::Visit, current: bool) -> Option<Card> {
    let data = app.world.data();
    if let Some(d) = app.dungeon_loot.iter().rev().find(|d| d.of(v.start)).filter(|d| !d.items.is_empty()) {
        return Some(of_dungeon(data, d));
    }
    let end = if current { i64::MAX } else { v.start + v.duration_ms.max(0) + 60_000 };
    let mut bags: Vec<(i32, u32)> = Vec::new();
    let mut items = Vec::new();
    for (id, f) in app.collection.drops_in(&v.dungeon, v.start, end) {
        let Some(item) = data.items.item(id).filter(|i| i.is_shareable()) else { continue };
        if let Some(b) = crate::profile::bag_id(&f.bag) {
            match bags.iter_mut().find(|x| x.0 == b) {
                Some(x) => x.1 += 1,
                None => bags.push((b, 1)),
            }
        }
        let ids: Vec<i32> = f.enchant_ids.iter().flatten().copied().filter(|e| *e >= 0).collect();
        let enchants =
            ids.iter().filter_map(|e| i16::try_from(*e).ok().and_then(|e| data.enchants.get(&e)).and_then(|e| e.name.clone())).collect();
        items.push((id, item.enchant_slots.is_some().then(|| ids.len().min(4)), enchants));
    }
    if items.is_empty() {
        return None;
    }
    let (who, look) = v.look.as_ref().map_or_else(
        || (app.characters.player_name.clone().unwrap_or_default(), (0, 0, 0)),
        |l| (l.player.split(',').next().unwrap_or("").trim().to_string(), (if l.skin > 0 { l.skin } else { l.class_type }, l.tex1, l.tex2)),
    );
    Some(gathered(&v.dungeon, &who, look, bags, items))
}

/// The highest of these bags: the later in the game's list of bags, the higher (a boosted one as its plain colour).
pub fn top_bag(bags: &[(i32, u32)]) -> i32 {
    let rank = |bag: i32| {
        let colour = lg_app::discord::bag_colour(bag);
        lg_gamedata::LOOT_BAGS.iter().position(|(id, _)| lg_app::discord::bag_colour(*id) == colour).unwrap_or(0)
    };
    bags.iter().map(|b| b.0).max_by_key(|b| rank(*b)).unwrap_or(1292)
}

/// Mockup: a sample dungeon's loot (`place`) all together, as yours: a few bags, their shareable items added up.
pub fn test_dungeon(data: &GameData, seed: u64, who: &str, look: (i32, i32, i32), place: &str) -> Card {
    let mut s = seed | 1;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s as usize
    };
    let item = |id: i32| data.items.item(id);
    let pool: Vec<i32> = data.items.collectible.iter().copied().filter(|id| item(*id).is_some_and(|i| i.slot_type != 10)).collect();
    let pick = |v: &Vec<i32>, r: usize| v.get(r % v.len().max(1)).copied();
    let st: Vec<i32> = pool.iter().copied().filter(|id| item(*id).is_some_and(|i| i.is_st() || i.labels.contains("TAB_ST"))).collect();
    let shiny: Vec<i32> = pool.iter().copied().filter(|id| item(*id).is_some_and(|i| i.is_shiny())).collect();
    let mut mats: Vec<i32> = data.items.items.values().filter(|i| i.is_shareable() && i.is_forge_material()).map(|i| i.id).collect();
    mats.sort_unstable();
    let names: Vec<String> = data.enchants.values().filter_map(|e| e.name.clone()).collect();
    let mut items: Vec<CardItem> = Vec::new();
    let mut add = |id: Option<i32>, rarity: Option<usize>, count: u32| {
        let Some(id) = id else { return };
        let slots = item(id).is_some_and(|i| i.enchant_slots.is_some());
        let rarity = if slots { rarity } else { None };
        let enchants = (0..rarity.unwrap_or(0)).filter_map(|k| names.get((id as usize + k * 7) % names.len().max(1)).cloned()).collect();
        items.push(CardItem { id, rarity, enchants, count });
    };
    add(pick(&shiny, next()), Some(3), 1);
    add(pick(&st, next()), Some(4), 1);
    let ut = pick(&pool, next());
    add(ut, Some(2), 2);
    add(ut, Some(0), 1);
    add(pick(&pool, next()), Some(1), 3);
    add(pick(&mats, next()), None, 4);
    add(pick(&mats, next()), None, 1);
    let bags = vec![(1295, 1), (1292, 3), (1291, 2)];
    Card {
        bag: top_bag(&bags),
        items,
        place: place.to_string(),
        who: who.to_string(),
        look,
        subtitle: format!("{who}'s loot from {place}"),
        bags,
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

    /// The character card's soft shadow behind a picture: its shape in black, spread, a little down and right
    /// (`radius` in the card's points, drawn at 2 pixels each as the character card is; stronger on dark themes).
    fn shadow(&mut self, im: &Image, x: i32, y: i32, radius: f32, dark: bool) {
        const K: f32 = 2.0;
        let strength = if dark { 0.8 } else { 0.45 };
        let (ox, oy) = (radius / 2.0 * K, radius * 0.75 * K);
        for (d, a) in [(0.0, 0.5), (radius * 0.35, 0.25), (radius * 0.7, 0.12)] {
            for (dx, dy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d)] {
                let (sx, sy) = ((x as f32 + ox + dx * K).round() as i32, (y as f32 + oy + dy * K).round() as i32);
                for yy in 0..im.h {
                    for xx in 0..im.w {
                        let al = f32::from(im.rgba[((yy * im.w + xx) * 4 + 3) as usize]) / 255.0;
                        if al > 0.0 {
                            self.blend(sx + xx as i32, sy + yy as i32, [0, 0, 0], al * strength * a / 4.0);
                        }
                    }
                }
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

/// How far below a line's top (as [`text`] places it) its highest drawn pixel is.
fn ink_top(font: &FontRef, px: f32, s: &str) -> f32 {
    let sf = font.as_scaled(PxScale::from(px));
    s.chars()
        .filter_map(|ch| font.outline_glyph(sf.glyph_id(ch).with_scale_and_position(PxScale::from(px), point(0.0, sf.ascent()))))
        .map(|o| o.px_bounds().min.y)
        .fold(f32::MAX, f32::min)
        .min(px)
}

/// The first row of a picture with anything drawn in it.
fn first_row(im: &Image) -> Option<i32> {
    (0..im.h).find(|y| (0..im.w).any(|x| im.rgba[((y * im.w + x) * 4 + 3) as usize] > 0)).map(|y| y as i32)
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

/// The card as a PNG, in the character card's look (a warm box, a gold edge, its top right corner cut off): the bag
/// big at the left, its colour's name and "from [the dungeon's portal]" beside it, the character that got it at the
/// right with its name under it; a line, then on a soft shade each item with its name, kind and rarity and what it is about.
pub fn png(icons: &mut Icons, data: &GameData, p: &Palette, card: &Card) -> Vec<u8> {
    // the theme's colours, as the character card takes them: the box a gradient of the paper toward the accent, the
    // accent's edge, a lighter line inside it; a text shadow on dark themes only
    let rgb = |c: Color32| -> Rgb { [c.r(), c.g(), c.b()] };
    let toward = |a: Color32, b: Color32, t: f64| rgb(crate::theme::mix(b, a, t));
    let dark = (0.2126 * f64::from(p.paper.r()) + 0.7152 * f64::from(p.paper.g()) + 0.0722 * f64::from(p.paper.b())) / 255.0 < 0.5;
    let (top, bottom) = (toward(p.paper, p.gold, 0.16), toward(p.paper, p.gold, 0.07));
    let edge = rgb(p.gold);
    let a = 80.0 / 255.0;
    let inner = [0, 1, 2].map(|k| (f32::from(top[k]) * (1.0 - a) + f32::from(rgb(p.gold_hover)[k]) * a).round() as u8);
    let ink = rgb(p.ink);
    let muted = rgb(p.ink_muted);
    let shadow: Option<Rgb> = dark.then_some([0, 0, 0]);
    const CUT: i32 = 36;
    let head = FontRef::try_from_slice(include_bytes!("../../../assets/fonts/Jersey10-Regular.ttf")).expect("font");
    let body = FontRef::try_from_slice(include_bytes!("../../../assets/fonts/Jersey15-Regular.ttf")).expect("font");
    let (w, pad, row_h, gap, tile) = (680, 28, 96, 12, 84);
    let head_h = 178;
    let n = card.items.len() as i32;
    let h = head_h + n * (row_h + gap) - gap + pad;
    let mut cv = Canvas::new(w as u32, h as u32, top);
    for y in 0..h {
        let t = y as f32 / h as f32;
        let c = [0, 1, 2].map(|k| (f32::from(top[k]) + (f32::from(bottom[k]) - f32::from(top[k])) * t) as u8);
        cv.rect(0, y, w, 1, c);
    }
    // the edge, a lighter line inside it, the corner cut off
    let frame = |cv: &mut Canvas, o: i32, th: i32, c: Rgb, cut: i32| {
        for y in o..h - o {
            for x in o..w - o {
                let on_side = x < o + th || x >= w - o - th || y < o + th || y >= h - o - th;
                let diag = (x - (w - o - cut)) - (y - o); // 0 on the cut's line
                let near_cut = x > w - o - cut - 1 && y < o + cut && (0..th + 1).contains(&diag);
                if near_cut || (on_side && diag < 0) {
                    cv.blend(x, y, c, 1.0);
                }
            }
        }
    };
    frame(&mut cv, 0, 3, edge, CUT);
    frame(&mut cv, 6, 1, inner, CUT - 2);
    for y in 0..CUT {
        for x in w - CUT + y + 1..w {
            let i = ((y * w + x) * 4) as usize;
            cv.px[i + 3] = 0;
        }
    }
    // the headline
    let colour = lg_app::discord::bag_colour(card.bag);
    let title = format!("{colour} Bag");
    let tc = match colour {
        "White" => ink,
        "Red" => RED,
        "Cyan" => CYAN,
        "Purple" => UT,
        "Blue" => [0x60, 0xA5, 0xFA],
        "Gold" => [0xFA, 0xCC, 0x15],
        "Pink" => [0xF4, 0x72, 0xB6],
        "Brown" => [0xC0, 0x8A, 0x5A],
        "Egg" | "Soulbound" => ink,
        _ => ST,
    };
    let st = |cv: &mut Canvas, f: &FontRef, px: f32, x: f32, y: f32, s: &str, c: Rgb| {
        if let Some(sh) = shadow {
            let o = (px / 24.0).max(1.0);
            text(cv, f, px, x + o, y + o, s, sh);
        }
        text(cv, f, px, x, y, s, c);
    };
    let mid = |cv: &mut Canvas, f: &FontRef, px: f32, cx: f32, y: f32, s: &str, c: Rgb| {
        st(cv, f, px, cx - width(f, px, s) / 2.0, y, s, c);
    };
    let portal = crate::fame_bonuses::portal_id(data, &card.place);
    let (who, look) = (card.who.as_str(), card.look);
    let bag_im = |icons: &mut Icons, size: u32| icons.object_image(data, card.bag).map(|im| outlined(&im, size));
    // cut to its pixels and grown as the others (a small sprite too)
    let portal_im = |icons: &mut Icons, size: u32| {
        portal.and_then(|p| {
            let k = icons.portal_boost(data, p);
            icons.fitted_image(data, p, 64, (size as f32 * k).round() as u32)
        })
    };
    let skin = |icons: &mut Icons, size: u32| icons.skin_picture(data, look.0, look.1, look.2, size);
    // the bag big at the left, its colour's name and "from [the dungeon's portal]" beside it
    if let Some(o) = bag_im(icons, 104) {
        cv.shadow(&o, pad - 4, 40, 3.0, dark);
        cv.image(&o, pad - 4, 40);
    }
    // the character's picture first: the title's top goes level with the top of what it shows
    let cx = w - pad - 14 - 56;
    let sk = (look.0 > 0).then(|| skin(icons, 88));
    let char_top = 30 + sk.as_ref().and_then(first_row).unwrap_or(0);
    let tx = (pad + 128) as f32;
    st(&mut cv, &head, 54.0, tx, char_top as f32 - ink_top(&head, 54.0, &title), &title, tc);
    if let Some(o) = portal_im(icons, 60) {
        st(&mut cv, &body, 28.0, tx, 114.0, "from", muted);
        let ox = (tx + width(&body, 28.0, "from") + 18.0) as i32;
        let (ox, oy) = (ox - (o.w as i32 - 60) / 2, 86 - (o.h as i32 - 60) / 2);
        cv.shadow(&o, ox, oy, 2.0, dark);
        cv.image(&o, ox, oy);
    }
    // the character that got it at the right, its name under it (its name a little left of the middle: the
    // weapon in its hand widens it to the right)
    if let Some(sk) = &sk {
        cv.shadow(sk, cx - 44, 30, 4.0, dark);
        cv.image(sk, cx - 44, 30);
    }
    mid(&mut cv, &body, 28.0, cx as f32 - 6.0, 122.0, who, edge);
    // a line before the loot
    cv.rect(pad, head_h - 14, w - 2 * pad, 2, inner);

    // the items: shiny ones first, then by rarity, the highest first (the bag's
    // order otherwise)
    if n > 0 {
        // one soft shade under the whole loot section in the card's own colour, deepened: darkest inside, fading out
        // past its edges into the card
        let (fx, fy) = (24.0f32, 18.0f32);
        let deep = [0, 1, 2].map(|k| (f32::from(top[k]) * if dark { 0.35 } else { 0.62 }) as u8);
        let (x0, x1) = (pad, w - pad);
        let (y0, y1) = (head_h - 2, head_h + n * (row_h + gap) - gap + 2);
        let (cx, cy) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
        let (hx, hy) = ((x1 - x0) as f32 / 2.0 - 10.0, (y1 - y0) as f32 / 2.0 - 10.0);
        for yy in (y0 - fy as i32).max(head_h - 10)..(y1 + fy as i32).min(h - 8) {
            for xx in (x0 - fx as i32).max(8)..(x1 + fx as i32).min(w - 8) {
                let dx = ((xx as f32 + 0.5 - cx).abs() - hx).max(0.0) / (fx + 10.0);
                let dy = ((yy as f32 + 0.5 - cy).abs() - hy).max(0.0) / (fy + 10.0);
                let d = (dx * dx + dy * dy).sqrt();
                if d < 1.0 {
                    let t = 1.0 - d;
                    cv.blend(xx, yy, deep, 0.75 * t * t * (3.0 - 2.0 * t));
                }
            }
        }
    }
    let mut items: Vec<&CardItem> = card.items.iter().collect();
    items.sort_by_key(|it| {
        let i = data.items.item(it.id);
        let shiny = i.is_some_and(|i| i.is_shiny());
        (std::cmp::Reverse(shiny), std::cmp::Reverse(it.rarity), std::cmp::Reverse(i.map_or(-1, |i| i.feed_power)))
    });
    for (k, it) in items.into_iter().enumerate() {
        let id = it.id;
        let y = head_h + k as i32 * (row_h + gap);
        let (bx, by) = (pad, y + (row_h - tile) / 2);
        let shiny = data.items.item(id).is_some_and(|i| i.is_shiny());
        let stars: [(f32, f32, f32); 4] = [(0.16, 0.15, 17.0), (0.85, 0.12, 9.0), (0.92, 0.48, 6.0), (0.85, 0.85, 18.0)];
        let b = tile as f32;
        if shiny {
            let (cx, cy, half) = (bx as f32 + b / 2.0, by as f32 + b / 2.0, b / 2.0);
            // a little past the item's square, the glow fading out there
            let m = -14;
            for yy in by + m..by + tile - m {
                for xx in (bx + m).max(8)..bx + tile - m {
                    let (px, py) = (xx as f32 + 0.5, yy as f32 + 0.5);
                    let d = (((px - cx) / half).powi(2) + ((py - cy) / half).powi(2)).sqrt();
                    let mut a: f32 = 0.10 * (1.0 - d * 0.75).max(0.0).powi(2);
                    for (sx, sy, r) in stars {
                        let (dx, dy) = (px - (bx as f32 + b * sx), py - (by as f32 + b * sy));
                        let sigma = r * 1.1;
                        a += 0.36 * (-(dx * dx + dy * dy) / (2.0 * sigma * sigma)).exp();
                    }
                    // fading out past the item's square as the shade does
                    {
                        let (ex, ey) = (((px - cx).abs() - (half - 10.0)).max(0.0), ((py - cy).abs() - (half - 10.0)).max(0.0));
                        let t = (1.0 - (ex * ex + ey * ey).sqrt() / 24.0).max(0.0);
                        a *= t * t * (3.0 - 2.0 * t);
                    }
                    cv.blend(xx, yy, MIST, a.min(0.45));
                }
            }
        }
        if let Some(im) = icons.object_image(data, id) {
            let o = outlined(&im, 64);
            cv.image(&o, bx + (tile - o.w as i32) / 2, by + (tile - o.h as i32) / 2);
        }
        if shiny {
            for (sx, sy, r) in stars {
                star(&mut cv, bx as f32 + b * sx, by as f32 + b * sy, r);
            }
        }
        if let Some(st) = it.rarity.and_then(stone) {
            cv.image(&st, bx + tile - 5 - st.w as i32, by + tile - 5 - st.h as i32);
        }
        let item = data.items.item(id);
        let tx = (bx + tile + 16) as f32;
        let tw = (w - pad - 12) as f32 - tx;
        let name = item.map_or(format!("Item {id}"), |i| i.name.clone());
        let name = if it.count > 1 { format!("{}× {name}", it.count) } else { name };
        let name = wrap(&head, 32.0, &name, tw, 1).concat();
        st(&mut cv, &head, 32.0, tx, (y + 8) as f32, &name, ink);
        let mut parts: Vec<(String, Rgb)> = Vec::new();
        if let Some(i) = item {
            if i.is_st() || i.labels.contains("TAB_ST") {
                parts.push(("ST".into(), ST));
            } else if i.labels.contains("TAB_UT") || i.is_ut() {
                parts.push(("UT".into(), UT));
            }
            if shiny {
                parts.push(("SHINY".into(), SHINY));
            }
        }
        if let Some(r) = it.rarity {
            parts.push((RARITY[r.min(4)].into(), RARITY_C[r.min(4)]));
        }
        let mut lx = tx;
        for (t, c) in &parts {
            text(&mut cv, &body, 22.0, lx, (y + 42) as f32, t, *c);
            lx += width(&body, 22.0, t) + 10.0;
        }
        let line = item.map_or(String::new(), |i| i.description.clone());
        let l = wrap(&body, 20.0, &line, tw, 1).concat();
        text(&mut cv, &body, 20.0, tx, (y + 68) as f32, &l, muted);
    }
    cv.png()
}
