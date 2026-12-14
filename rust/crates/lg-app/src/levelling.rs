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
    /// A base stat rose: which (an index into [`STATS`]), from, to, and how many greater pots it took.
    Stat(usize, i32, i32, i32),
    /// Pots of a stat got in a trade: which, how many, how many of them greater.
    Traded(usize, i32, i32),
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
            Kind::Stat(s, from, to, g) => format!("{at},{ch},{fame},S,{s},{from},{to},{g}"),
            Kind::Traded(s, n, g) => format!("{at},{ch},{fame},T,{s},{n},{g}"),
        }
    }

    pub fn parse(line: &str) -> Option<Mark> {
        let f: Vec<&str> = line.trim().split(',').collect();
        let (at, char_id, fame) = (f.first()?.parse().ok()?, f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?);
        let int = |k: usize| f.get(k).and_then(|s| s.parse::<i32>().ok());
        let stat = |k: usize| f.get(k).and_then(|s| s.parse::<usize>().ok()).filter(|s| *s < STATS.len());
        let kind = match *f.get(3)? {
            "L" => Kind::Level(int(4)?),
            // the greater pots' count came later: none in older lines
            "S" => Kind::Stat(stat(4)?, int(5)?, int(6)?, int(7).unwrap_or(0)),
            "T" => Kind::Traded(stat(4)?, int(5)?, int(6).unwrap_or(0)),
            _ => return None,
        };
        Some(Mark { at, char_id, fame, kind })
    }
}

/// The stat a stat pot raises (an index into [`STATS`]) and whether it is a greater one; soulbound ones too.
pub fn pot(data: &GameData, item: i32) -> Option<(usize, bool)> {
    let i = data.items.item(item)?;
    if !i.labels.contains("STATPOTION") {
        return None;
    }
    let name = i.name.trim_end_matches(" (SB)");
    let s = STATS.iter().position(|s| name.ends_with(&format!("Potion of {s}")))?;
    Some((s, name.starts_with("Greater ")))
}

/// The pot of a stat (plain or greater), for its picture.
pub fn pot_item(data: &GameData, stat: usize, greater: bool) -> Option<i32> {
    let name = format!("{}Potion of {}", if greater { "Greater " } else { "" }, STATS.get(stat)?);
    data.items.items.values().filter(|i| i.name == name).map(|i| i.id).min()
}

/// A pot used counts for a stat's rise this long after (the game can be slow to show the new stat).
const USED_MS: i64 = 10 * 60_000;

#[derive(Debug, Default)]
pub struct Levelling {
    pub marks: Vec<Mark>,
    pub dirty: bool,
    /// The last reading of each character this run: its level and base stats.
    last: HashMap<i32, (i32, [i32; 8])>,
    /// The stat pots used lately, until a rise takes them: when, which stat, greater, fame then.
    used: Vec<(i64, usize, bool, i64)>,
}

impl Levelling {
    pub fn load(dir: &std::path::Path) -> Levelling {
        let marks = std::fs::read_to_string(dir.join(FILE)).map(|t| t.lines().filter_map(Mark::parse).collect()).unwrap_or_default();
        Levelling { marks, ..Default::default() }
    }

    /// An item used (yours): a stat pot is remembered, for the rise it brings to tell a greater one.
    pub fn used(&mut self, data: &GameData, item: i32, fame: i64, now: i64) {
        if let Some((s, greater)) = pot(data, item) {
            crate::applog::line("levelling", &format!("used a {}pot of {}", if greater { "greater " } else { "" }, STATS[s]));
            self.used.push((now, s, greater, fame));
        }
    }

    /// A reading of the character played: its level, base stats and fame.
    pub fn seen(&mut self, char_id: i32, level: i32, base: [i32; 8], fame: i64, now: i64) {
        self.used.retain(|u| now - u.0 <= USED_MS);
        if level <= 0 {
            return;
        }
        let first = !self.last.contains_key(&char_id);
        if first {
            crate::applog::line("levelling", &format!("watching character {char_id}: level {level}, base stats {base:?}"));
        }
        if let Some((was, before)) = self.last.insert(char_id, (level, base)) {
            if level > was {
                crate::applog::line("levelling", &format!("character {char_id}: level {was} -> {level}"));
                self.marks.push(Mark { at: now, char_id, fame, kind: Kind::Level(level) });
                self.dirty = true;
            } else if level == was {
                for (s, (&b, &n)) in before.iter().zip(base.iter()).enumerate() {
                    if n > b {
                        crate::applog::line("levelling", &format!("character {char_id}: {} {b} -> {n} at {fame} fame", STATS[s]));
                        let greater = self.used.iter().filter(|u| u.1 == s && u.2).count() as i32;
                        // marked where the first of its pots was drunk, when the rise shows up later
                        let (at, fame) = self.used.iter().find(|u| u.1 == s).map_or((now, fame), |u| (u.0, u.3));
                        self.used.retain(|u| u.1 != s);
                        self.marks.push(Mark { at, char_id, fame, kind: Kind::Stat(s, b, n, greater) });
                        self.dirty = true;
                    }
                }
            }
        }
    }

    /// A trade went through: the items got in it.
    pub fn traded(&mut self, data: &GameData, char_id: i32, got: &[i32], fame: i64, now: i64) {
        let mut n = [(0, 0); 8];
        for &i in got {
            if let Some((s, greater)) = pot(data, i) {
                n[s].0 += 1;
                n[s].1 += i32::from(greater);
            }
        }
        for (s, &(k, g)) in n.iter().enumerate().filter(|(_, k)| k.0 > 0) {
            self.marks.push(Mark { at: now, char_id, fame, kind: Kind::Traded(s, k, g) });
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
        for kind in [Kind::Level(20), Kind::Stat(2, 50, 52, 1), Kind::Traded(7, 3, 1)] {
            let m = Mark { at: 1_700_000_000_000, char_id: 42, fame: 1234, kind };
            assert_eq!(Mark::parse(&m.line()), Some(m));
        }
        assert_eq!(Mark::parse("1,2,3,S,9,1,2"), None);
        // a line from before the greater pots' count
        assert_eq!(Mark::parse("1,2,3,S,2,1,2").map(|m| m.kind), Some(Kind::Stat(2, 1, 2, 0)));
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
        assert_eq!(kinds, vec![Kind::Level(20), Kind::Stat(0, 130, 135, 0), Kind::Stat(2, 22, 23, 0)]);
        assert!(l.of(1).all(|m| m.fame >= 12));
        // a greater pot of attack used just before its rise (the stat as remembered, the game data not needed)
        // its rise shows up two minutes later: still the greater pot, marked where it was drunk
        l.used.push((12, 2, true, 15));
        b[2] += 2;
        l.seen(1, 20, b, 16, 120_012);
        assert_eq!(l.of(1).last().map(|m| (m.kind, m.fame, m.at)), Some((Kind::Stat(2, 23, 25, 1), 15, 12)));
        assert!(l.used.is_empty());
    }
}
