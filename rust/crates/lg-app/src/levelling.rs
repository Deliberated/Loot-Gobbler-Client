//! Each character's way to level 20 and 8/8 (the app's own, `levelling_log.txt`): the levels it reached, the stat
//! pots it drank and the pots it got in trades, each at the fame the character had then.
//!
//! A pot drunk is told by a base stat rising while the level stays: a level-up raises stats too, so a rise in the
//! same reading as a level-up counts as the level's. Only readings of this run of the app are compared (what changed
//! while the app was off has no fame of its own).

use lg_gamedata::GameData;
use std::collections::HashMap;

/// The file: one "at,char,fame,kind,..." line each.
pub const FILE: &str = "levelling_log.txt";

/// The stats in the game's order (the base stats', the classes' maxima's).
pub const STATS: [&str; 8] = ["Life", "Mana", "Attack", "Defense", "Speed", "Dexterity", "Vitality", "Wisdom"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The character reached this level.
    Level(i32),
    /// A base stat rose: which (an index into [`STATS`]), from, to.
    Stat(usize, i32, i32),
    /// Pots of a stat got in a trade: which, how many.
    Traded(usize, i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    pub at: i64,
    pub char_id: i32,
    /// The character's fame then.
    pub fame: i64,
    pub kind: Kind,
}

impl Mark {
    pub fn line(&self) -> String {
        let (at, ch, fame) = (self.at, self.char_id, self.fame);
        match self.kind {
            Kind::Level(l) => format!("{at},{ch},{fame},L,{l}"),
            Kind::Stat(s, from, to) => format!("{at},{ch},{fame},S,{s},{from},{to}"),
            Kind::Traded(s, n) => format!("{at},{ch},{fame},T,{s},{n}"),
        }
    }

    pub fn parse(line: &str) -> Option<Mark> {
        let f: Vec<&str> = line.trim().split(',').collect();
        let (at, char_id, fame) = (f.first()?.parse().ok()?, f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?);
        let int = |k: usize| f.get(k).and_then(|s| s.parse::<i32>().ok());
        let stat = |k: usize| f.get(k).and_then(|s| s.parse::<usize>().ok()).filter(|s| *s < STATS.len());
        let kind = match *f.get(3)? {
            "L" => Kind::Level(int(4)?),
            "S" => Kind::Stat(stat(4)?, int(5)?, int(6)?),
            "T" => Kind::Traded(stat(4)?, int(5)?),
            _ => return None,
        };
        Some(Mark { at, char_id, fame, kind })
    }
}

/// The stat a stat pot raises (an index into [`STATS`]), greater ones and soulbound ones too.
pub fn pot_stat(data: &GameData, item: i32) -> Option<usize> {
    let i = data.items.item(item)?;
    if !i.labels.contains("STATPOTION") {
        return None;
    }
    let name = i.name.trim_end_matches(" (SB)");
    STATS.iter().position(|s| name.ends_with(&format!("Potion of {s}")))
}

/// The plain pot of a stat, for its picture.
pub fn pot_item(data: &GameData, stat: usize) -> Option<i32> {
    let name = format!("Potion of {}", STATS.get(stat)?);
    data.items.items.values().filter(|i| i.name == name).map(|i| i.id).min()
}

#[derive(Debug, Default)]
pub struct Levelling {
    pub marks: Vec<Mark>,
    pub dirty: bool,
    /// The last reading of each character this run: its level and base stats.
    last: HashMap<i32, (i32, [i32; 8])>,
}

impl Levelling {
    pub fn load(dir: &std::path::Path) -> Levelling {
        let marks = std::fs::read_to_string(dir.join(FILE)).map(|t| t.lines().filter_map(Mark::parse).collect()).unwrap_or_default();
        Levelling { marks, ..Default::default() }
    }

    /// A reading of the character played: its level, base stats and fame.
    pub fn seen(&mut self, char_id: i32, level: i32, base: [i32; 8], fame: i64, now: i64) {
        if level <= 0 {
            return;
        }
        if let Some((was, before)) = self.last.insert(char_id, (level, base)) {
            let mut put = |kind| {
                self.marks.push(Mark { at: now, char_id, fame, kind });
                self.dirty = true;
            };
            if level > was {
                put(Kind::Level(level));
            } else if level == was {
                for (s, (&b, &n)) in before.iter().zip(base.iter()).enumerate() {
                    if n > b {
                        put(Kind::Stat(s, b, n));
                    }
                }
            }
        }
    }

    /// A trade went through: the items got in it.
    pub fn traded(&mut self, data: &GameData, char_id: i32, got: &[i32], fame: i64, now: i64) {
        let mut n = [0; 8];
        for &i in got {
            if let Some(s) = pot_stat(data, i) {
                n[s] += 1;
            }
        }
        for (s, &k) in n.iter().enumerate().filter(|(_, k)| **k > 0) {
            self.marks.push(Mark { at: now, char_id, fame, kind: Kind::Traded(s, k) });
            self.dirty = true;
        }
    }

    /// A character's marks, oldest first.
    pub fn of(&self, char_id: i32) -> impl Iterator<Item = &Mark> {
        self.marks.iter().filter(move |m| m.char_id == char_id)
    }

    pub fn lines(&self, end: &str) -> String {
        self.marks.iter().map(|m| format!("{}{end}", m.line())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_read_back() {
        for kind in [Kind::Level(20), Kind::Stat(2, 50, 51), Kind::Traded(7, 3)] {
            let m = Mark { at: 1_700_000_000_000, char_id: 42, fame: 1234, kind };
            assert_eq!(Mark::parse(&m.line()), Some(m));
        }
        assert_eq!(Mark::parse("1,2,3,S,9,1,2"), None);
    }

    #[test]
    fn pots_are_rises_without_a_level_up() {
        let mut l = Levelling::default();
        let mut b = [100, 100, 20, 0, 20, 20, 20, 20];
        l.seen(1, 19, b, 10, 0);
        // the level-up raises stats: no pots
        b[2] += 2;
        b[0] += 30;
        l.seen(1, 20, b, 12, 5);
        // a pot of attack and one of life
        b[2] += 1;
        b[0] += 5;
        l.seen(1, 20, b, 15, 10);
        let kinds: Vec<Kind> = l.of(1).map(|m| m.kind).collect();
        assert_eq!(kinds, vec![Kind::Level(20), Kind::Stat(0, 130, 135), Kind::Stat(2, 22, 23)]);
        assert!(l.of(1).all(|m| m.fame >= 12));
    }
}
