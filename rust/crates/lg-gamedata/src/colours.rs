//! An untiered item's colour, from its picture (for the C-UPE game mode: every UT item of a run's loadout of one
//! colour): the strongest colour among its pixels, the black outline and deep shade left out; swords, daggers and
//! katanas by their blade (the half towards the tip), not their handle.

use crate::sprites::Image;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Pink,
    White,
    Black,
}

impl Colour {
    pub const ALL: [Colour; 10] = [
        Colour::Red,
        Colour::Orange,
        Colour::Yellow,
        Colour::Green,
        Colour::Cyan,
        Colour::Blue,
        Colour::Purple,
        Colour::Pink,
        Colour::White,
        Colour::Black,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Colour::Red => "Red",
            Colour::Orange => "Orange",
            Colour::Yellow => "Yellow",
            Colour::Green => "Green",
            Colour::Cyan => "Cyan",
            Colour::Blue => "Blue",
            Colour::Purple => "Purple",
            Colour::Pink => "Pink",
            Colour::White => "White",
            Colour::Black => "Black",
        }
    }

    pub fn by_name(name: &str) -> Option<Colour> {
        Colour::ALL.into_iter().find(|c| c.name().eq_ignore_ascii_case(name))
    }

    /// How the colour is shown (its swatch).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Colour::Red => [192, 38, 38],
            Colour::Orange => [214, 112, 26],
            Colour::Yellow => [212, 176, 34],
            Colour::Green => [48, 156, 58],
            Colour::Cyan => [34, 166, 178],
            Colour::Blue => [50, 88, 204],
            Colour::Purple => [128, 62, 194],
            Colour::Pink => [206, 78, 162],
            Colour::White => [226, 226, 226],
            Colour::Black => [38, 38, 42],
        }
    }
}

/// The families counted (brown and grey only while counting: brown is shown as orange, grey as black).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fam {
    C(Colour),
    Brown,
    Grey,
}

const SLOT_SWORD: i32 = 1;
const SLOT_DAGGER: i32 = 2;
const SLOT_KATANA: i32 = 24;

fn hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

fn family(h: f32, v: f32) -> Fam {
    let d = h * 360.0;
    let c = match d {
        d if d < 12.0 => Colour::Red,
        d if d < 40.0 => {
            if v < 0.55 {
                return Fam::Brown;
            }
            Colour::Orange
        }
        d if d < 70.0 => Colour::Yellow,
        d if d < 160.0 => Colour::Green,
        d if d < 200.0 => Colour::Cyan,
        d if d < 255.0 => Colour::Blue,
        d if d < 290.0 => Colour::Purple,
        d if d < 345.0 => Colour::Pink,
        _ => Colour::Red,
    };
    Fam::C(c)
}

/// What a C-UPE run is played in: a group of colours. Its parts each take one of their colours; an item fits with
/// `need` of its parts among its colours: one colour alone; any of red, orange, yellow (or red, orange, pink); blue or
/// cyan with green; two of blue, cyan, purple; purple with pink; every part of a rainbow.
#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    /// As saved in a run's mode (`CUPE:<code>`).
    pub code: &'static str,
    /// As shown.
    pub label: &'static str,
    pub parts: &'static [&'static [Colour]],
    pub need: usize,
    pub rainbow: bool,
}

use Colour as K;

/// A colour alone.
const fn one(code: &'static str, parts: &'static [&'static [Colour]]) -> Group {
    Group { code, label: code, parts, need: 1, rainbow: false }
}

pub const GROUPS: [Group; 16] = [
    Group { code: "RedOrangeYellow", label: "Red, Orange, Yellow", parts: &[&[K::Red, K::Orange, K::Yellow]], need: 1, rainbow: false },
    Group { code: "RedOrangePink", label: "Red, Orange, Pink", parts: &[&[K::Red, K::Orange, K::Pink]], need: 1, rainbow: false },
    Group { code: "BlueGreen", label: "Blue or Cyan, Green", parts: &[&[K::Blue, K::Cyan], &[K::Green]], need: 2, rainbow: false },
    Group { code: "BluePurple", label: "Blue, Cyan, Purple", parts: &[&[K::Blue], &[K::Cyan], &[K::Purple]], need: 2, rainbow: false },
    Group { code: "PurplePink", label: "Purple, Pink", parts: &[&[K::Purple], &[K::Pink]], need: 2, rainbow: false },
    Group {
        code: "Rainbow",
        label: "Rainbow",
        parts: &[&[K::Red, K::Orange], &[K::Blue, K::Cyan], &[K::Yellow, K::Orange], &[K::Green]],
        need: 4,
        rainbow: true,
    },
    one("Red", &[&[K::Red]]),
    one("Orange", &[&[K::Orange]]),
    one("Yellow", &[&[K::Yellow]]),
    one("Green", &[&[K::Green]]),
    one("Cyan", &[&[K::Cyan]]),
    one("Blue", &[&[K::Blue]]),
    one("Purple", &[&[K::Purple]]),
    one("Pink", &[&[K::Pink]]),
    one("White", &[&[K::White]]),
    one("Black", &[&[K::Black]]),
];

impl Group {
    /// The group saved as `code`.
    pub fn by_code(code: &str) -> Option<&'static Group> {
        GROUPS.iter().find(|g| g.code.eq_ignore_ascii_case(code))
    }

    /// Whether an item of these colours fits a run of this group: `need` of its parts among them.
    pub fn fits(&self, colours: &[Colour]) -> bool {
        self.parts.iter().filter(|p| p.iter().any(|c| colours.contains(c))).count() >= self.need
    }

    /// The colours its bar and badge blend, in order.
    pub fn blend(&self) -> Vec<Colour> {
        if self.rainbow {
            vec![K::Red, K::Orange, K::Yellow, K::Green, K::Cyan, K::Blue, K::Purple]
        } else {
            self.parts.iter().flat_map(|p| p.iter().copied()).collect()
        }
    }

    /// Whether it is pale (dark text on it).
    pub fn light(&self) -> bool {
        self.code == "White" || self.code == "Yellow"
    }
}

/// How close a second colour must come to the first (its light against the winner's) to count too.
pub const SECOND_AT: f32 = 0.6;

/// An item's colours from its picture: the strongest, and a second real colour (not the black or white of shading
/// and highlights) close behind it; an item fits a C-UPE of any of them.
pub fn colours_of(img: &Image, slot_type: i32) -> Vec<Colour> {
    let Some(j) = judge(img, slot_type) else { return Vec::new() };
    let mut out = vec![j.colour];
    if let Some((c, ratio)) = j.second
        && ratio >= SECOND_AT
        && !matches!(c, Colour::White | Colour::Black)
    {
        out.push(c);
    }
    out
}

/// Whether an item counts for C-UPE: an untiered (not set) item that can be equipped, not a test or rehearsal copy.
pub fn counts(item: &crate::items::Item) -> bool {
    item.is_ut()
        && !item.is_st()
        && item.slot_type != 0
        && item.slot_type != 10
        && !item.name.trim().is_empty()
        && !["Test", "(Rehearsal)", "SpecPen"].iter().any(|w| item.name.contains(w))
}

/// An item's colour as judged from its picture, how much of the counted light is its, and the runner-up colour with
/// its light as a share of the winner's (near 1: a close call).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Judged {
    pub colour: Colour,
    pub share: f32,
    pub second: Option<(Colour, f32)>,
}

/// An item's colour from its picture and slot type; None for a picture without colour to judge.
pub fn of(img: &Image, slot_type: i32) -> Option<Colour> {
    judge(img, slot_type).map(|j| j.colour)
}

impl Colour {
    /// Where the colour stands on the colour wheel (degrees; None for white and black).
    pub fn hue(self) -> Option<f32> {
        Some(match self {
            Colour::Red => 0.0,
            Colour::Orange => 26.0,
            Colour::Yellow => 55.0,
            Colour::Green => 115.0,
            Colour::Cyan => 180.0,
            Colour::Blue => 228.0,
            Colour::Purple => 272.0,
            Colour::Pink => 318.0,
            Colour::White | Colour::Black => return None,
        })
    }
}

/// A colour of your own, a spot on the colour circle: its hue (degrees) and how far out it is (`r`: 0 the white
/// middle, about 0.45 the pure colour, 1 the black rim), and how far an item's colour may be from it: in hue
/// (`within`, degrees) and in lightness (`shade`, a share of the radius).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Own {
    pub hue: f32,
    pub within: f32,
    pub r: f32,
    pub shade: f32,
}

impl Default for Own {
    fn default() -> Own {
        Own { hue: 200.0, within: 20.0, r: 0.5, shade: 0.25 }
    }
}

/// Where the pure colours stand on the circle's radius.
pub const PURE_R: f32 = 0.45;

/// Where an item's colour stands on the circle: measured (its pixels of that colour), else the colour's usual place;
/// white in the middle, black at the rim (no hue).
pub fn spot(hues: &[(Colour, f32, f32)], c: Colour) -> (Option<f32>, f32) {
    match c {
        Colour::White => (None, 0.04),
        Colour::Black => (None, 1.0),
        c => hues.iter().find(|(k, _, _)| *k == c).map_or((c.hue(), PURE_R), |(_, h, r)| (Some(*h), *r)),
    }
}

/// Whether an item fits a colour of your own: one of its colours (as reviewed) near the spot, in hue and lightness
/// (white and black by lightness alone).
pub fn own_fits(data: &crate::GameData, id: i32, own: &Own) -> bool {
    let Some(cs) = data.ut_colours.get(&id) else { return false };
    let hues = data.ut_hues.get(&id).map_or(&[][..], |v| v.as_slice());
    cs.iter().any(|c| {
        let (h, r) = spot(hues, *c);
        (r - own.r).abs() <= own.shade && h.is_none_or(|h| hue_gap(h, own.hue) <= own.within)
    })
}

/// Every C-UPE item that fits a colour of your own (any slot), in id order.
pub fn own_items(data: &crate::GameData, own: &Own) -> Vec<i32> {
    let mut out: Vec<i32> =
        data.ut_colours.keys().copied().filter(|id| data.items.item(*id).is_some_and(counts) && own_fits(data, *id, own)).collect();
    out.sort_unstable();
    out
}

/// How a spot on the circle is shown: white in the middle, the deep pure colour at [`PURE_R`], black at the rim.
pub fn own_rgb(hue: f32, r: f32) -> [u8; 3] {
    let (s, v) = (0.86, 0.72);
    let h = hue.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (pr, pg, pb) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let pure = [pr + m, pg + m, pb + m];
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let out: Vec<f32> = if r <= PURE_R {
        let t = (r / PURE_R).clamp(0.0, 1.0);
        pure.iter().map(|p| mix(0.95, *p, t)).collect()
    } else {
        let t = ((r - PURE_R) / (1.0 - PURE_R)).clamp(0.0, 1.0);
        pure.iter().map(|p| mix(*p, 0.08, t)).collect()
    };
    [(out[0] * 255.0) as u8, (out[1] * 255.0) as u8, (out[2] * 255.0) as u8]
}

/// How far apart two hues are around the wheel (0..180 degrees).
pub fn hue_gap(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Where an item's colours stand on the colour circle: for each colour among its pixels (as [`judge`] counts them, brown
/// as orange), the average hue of those pixels and how far out (1 less their lightness: pale near the middle, dark near
/// the rim), if it is a fair share (a fifth of the strongest colour's) of them.
pub fn hues(img: &Image, slot_type: i32) -> Vec<(Colour, f32, f32)> {
    let blade = [SLOT_SWORD, SLOT_DAGGER, SLOT_KATANA].contains(&slot_type);
    let (w, h) = (img.w as usize, img.h as usize);
    // per colour: weight, the weighted hue as a point on the circle, the weighted lightness
    let mut acc: Vec<(Colour, f32, f32, f32, f32)> = Vec::new();
    for (i, px) in img.rgba.as_chunks::<4>().0.iter().enumerate() {
        if px[3] < 128 {
            continue;
        }
        let (hh, s, v) = hsv(px[0], px[1], px[2]);
        if v < 0.2 || s < 0.4 || (v < 0.35 && s < 0.55) {
            continue;
        }
        if blade && w > 1 && h > 1 {
            let (x, y) = (i % w, i / w);
            if ((x + (h - 1 - y)) as f32 / (w + h - 2) as f32) < 0.5 {
                continue;
            }
        }
        let c = match family(hh, v) {
            Fam::C(c) => c,
            Fam::Brown | Fam::Grey => Colour::Orange,
        };
        let wgt = 0.4 + s * s * v;
        let a = hh * std::f32::consts::TAU;
        let light = v * (1.0 - s / 2.0);
        match acc.iter_mut().find(|x| x.0 == c) {
            Some(x) => {
                x.1 += wgt;
                x.2 += wgt * a.cos();
                x.3 += wgt * a.sin();
                x.4 += wgt * light;
            }
            None => acc.push((c, wgt, wgt * a.cos(), wgt * a.sin(), wgt * light)),
        }
    }
    let top = acc.iter().map(|x| x.1).fold(0.0, f32::max);
    acc.into_iter()
        .filter(|x| x.1 >= top * 0.2)
        .map(|(c, wgt, cx, sy, l)| (c, sy.atan2(cx).to_degrees().rem_euclid(360.0), (1.0 - l / wgt).clamp(0.0, 1.0)))
        .collect()
}

/// [`of`] with how sure it is.
pub fn judge(img: &Image, slot_type: i32) -> Option<Judged> {
    let blade = [SLOT_SWORD, SLOT_DAGGER, SLOT_KATANA].contains(&slot_type);
    let (w, h) = (img.w as usize, img.h as usize);
    let mut counts: Vec<(Fam, f32)> = Vec::new();
    let mut add = |f: Fam, n: f32| match counts.iter_mut().find(|c| c.0 == f) {
        Some(c) => c.1 += n,
        None => counts.push((f, n)),
    };
    for (i, px) in img.rgba.as_chunks::<4>().0.iter().enumerate() {
        if px[3] < 128 {
            continue;
        }
        let (hh, s, v) = hsv(px[0], px[1], px[2]);
        if v < 0.2 {
            continue; // the outline and deep shade
        }
        if blade && w > 1 && h > 1 {
            let (x, y) = (i % w, i / w);
            // 0 at the handle (bottom left), 1 at the tip
            let t = (x + (h - 1 - y)) as f32 / (w + h - 2) as f32;
            if t < 0.5 {
                continue;
            }
        }
        // dull pixels are white, grey or black; a dark one with a clear hue counts as its colour (dark blue is blue)
        if s < 0.4 || (v < 0.35 && s < 0.55) {
            let f = if v > 0.75 && s < 0.25 {
                Fam::C(Colour::White)
            } else if v > 0.4 {
                Fam::Grey
            } else {
                Fam::C(Colour::Black)
            };
            add(f, 0.6);
        } else {
            let f = family(hh, v);
            let weight = if f == Fam::Brown { 0.5 } else { 1.0 };
            add(f, weight * (0.4 + s * s * v) * 1.6); // strong colours weigh more
        }
    }
    let total: f32 = counts.iter().map(|c| c.1).sum();
    if total <= 0.0 {
        return None;
    }
    let plain = |f: Fam| matches!(f, Fam::C(Colour::White) | Fam::C(Colour::Black) | Fam::Grey);
    let biggest = |only_colours: bool| {
        counts
            .iter()
            .filter(|c| !only_colours || !plain(c.0))
            .fold(None::<(Fam, f32)>, |best, c| if best.is_none_or(|b| c.1 > b.1) { Some(*c) } else { best })
            .map(|c| c.0)
    };
    let coloured: f32 = counts.iter().filter(|c| !plain(c.0)).map(|c| c.1).sum();
    let mut main = if coloured > 0.0 && coloured / total >= 0.3 { biggest(true) } else { biggest(false) }?;
    let count_of = |f: Fam| counts.iter().find(|c| c.0 == f).map_or(0.0, |c| c.1);
    if main == Fam::Grey && count_of(Fam::C(Colour::White)) > 0.0 && count_of(Fam::C(Colour::White)) >= count_of(Fam::Grey) * 0.6 {
        main = Fam::C(Colour::White);
    }
    let shown = |f: Fam| match f {
        Fam::C(c) => c,
        Fam::Brown => Colour::Orange,
        Fam::Grey => Colour::Black,
    };
    let colour = shown(main);
    // the light per colour as shown (brown with orange, grey with black)
    let mut by: Vec<(Colour, f32)> = Vec::new();
    for (f, n) in &counts {
        match by.iter_mut().find(|b| b.0 == shown(*f)) {
            Some(b) => b.1 += n,
            None => by.push((shown(*f), *n)),
        }
    }
    let mine = by.iter().find(|b| b.0 == colour).map_or(0.0, |b| b.1);
    let second = by
        .iter()
        .filter(|b| b.0 != colour)
        .fold(None::<(Colour, f32)>, |best, b| if best.is_none_or(|x| b.1 > x.1) { Some(*b) } else { best })
        .map(|(c, n)| (c, if mine > 0.0 { n / mine } else { 1.0 }));
    Some(Judged { colour, share: mine / total, second })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Image {
        let mut rgba = Vec::new();
        for y in 0..h {
            for x in 0..w {
                rgba.extend(f(x, y));
            }
        }
        Image { w, h, rgba }
    }

    #[test]
    fn the_strongest_colour_counts_not_the_outline() {
        // a red ring in a black outline
        let ring = picture(8, 8, |x, y| if x == 0 || y == 0 || x == 7 || y == 7 { [0, 0, 0, 255] } else { [210, 40, 40, 255] });
        assert_eq!(of(&ring, 9), Some(Colour::Red));
        let none = picture(4, 4, |_, _| [0, 0, 0, 0]);
        assert_eq!(of(&none, 9), None);
    }

    #[test]
    fn a_sword_is_its_blade() {
        // a blue blade (upper right) on a big orange handle (lower left)
        let sword = picture(8, 8, |x, y| {
            let t = (x + (7 - y)) as f32 / 14.0;
            if t >= 0.5 { [70, 110, 230, 255] } else { [235, 140, 40, 255] }
        });
        assert_eq!(of(&sword, SLOT_SWORD), Some(Colour::Blue));
    }
}
