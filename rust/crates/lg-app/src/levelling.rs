//! Each character's way to level 20 and 8/8 (the app's own, `levelling_log.txt`): the levels it reached, the stat
//! pots it drank and the ones it got (in a dungeon, or traded from a player), each at the fame the character had then.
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
    /// Pots of a stat got in a trade (from [`Mark::from`], the player): which, how many, how many of them greater.
    Traded(usize, i32, i32),
    /// Pots of a stat come into the inventory in a dungeon ([`Mark::from`]): which, how many, how many greater.
    Got(usize, i32, i32),
    /// An exaltation gained by the character's class while it was played: which stat, its exaltations now (1 to 5).
    Exalt(usize, i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at: i64,
    pub char_id: i32,
    /// The character's fame then.
    pub fame: i64,
    pub kind: Kind,
    /// Where pots got came from: the dungeon, or the player traded with ("" when not known); a level's place.
    pub from: String,
    /// How long the character had been played then, as far as the Gobbler watched it (0 when not known).
    pub played: i64,
}

impl Mark {
    pub fn line(&self) -> String {
        let (at, ch, fame) = (self.at, self.char_id, self.fame);
        // the time played rides on the kind's letter: "L:123456"
        let p = if self.played > 0 { format!(":{}", self.played) } else { String::new() };
        let from = self.from.replace(',', " ");
        match self.kind {
            Kind::Level(l) => format!("{at},{ch},{fame},L{p},{l},{from}"),
            Kind::Stat(s, a, b, g) => format!("{at},{ch},{fame},S{p},{s},{a},{b},{g}"),
            Kind::Traded(s, n, g) => format!("{at},{ch},{fame},T{p},{s},{n},{g},{from}"),
            Kind::Got(s, n, g) => format!("{at},{ch},{fame},G{p},{s},{n},{g},{from}"),
            Kind::Exalt(s, l) => format!("{at},{ch},{fame},X{p},{s},{l},{from}"),
        }
    }

    pub fn parse(line: &str) -> Option<Mark> {
        let f: Vec<&str> = line.trim().split(',').collect();
        let (at, char_id, fame) = (f.first()?.parse().ok()?, f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?);
        let int = |k: usize| f.get(k).and_then(|s| s.parse::<i32>().ok());
        let stat = |k: usize| f.get(k).and_then(|s| s.parse::<usize>().ok()).filter(|s| *s < STATS.len());
        let (letter, played) = match f.get(3)?.split_once(':') {
            Some((l, p)) => (l, p.parse().ok()?),
            None => (*f.get(3)?, 0),
        };
        let kind = match letter {
            "L" => Kind::Level(int(4)?),
            // the greater pots' count came later: none in older lines
            "S" => Kind::Stat(stat(4)?, int(5)?, int(6)?, int(7).unwrap_or(0)),
            "T" => Kind::Traded(stat(4)?, int(5)?, int(6).unwrap_or(0)),
            "G" => Kind::Got(stat(4)?, int(5)?, int(6)?),
            "X" => Kind::Exalt(stat(4)?, int(5)?),
            _ => return None,
        };
        let from = match kind {
            Kind::Traded(..) | Kind::Got(..) => f.get(7..).map(|r| r.join(",")).unwrap_or_default(),
            Kind::Level(_) => f.get(5..).map(|r| r.join(",")).unwrap_or_default(),
            Kind::Exalt(..) => f.get(6..).map(|r| r.join(",")).unwrap_or_default(),
            Kind::Stat(..) => String::new(),
        };
        Some(Mark { at, char_id, fame, kind, from, played })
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

/// A player's name with their look as seen now, for drawing them: "name|class|skin|tex1|tex2" (the name alone when
/// they are not in sight).
pub fn with_look(w: &lg_world::World, name: &str) -> String {
    let data = w.data();
    let found = w
        .entities
        .values()
        .find(|e| e.is_player && !name.trim().is_empty() && w.display_name(e).ok().flatten().is_some_and(|n| n.eq_ignore_ascii_case(name)));
    let Some(e) = found else { return name.to_string() };
    let int = |t: u8| e.value(t).unwrap_or(0);
    let texture = |v: i32| if v == 0 || (v as u32 >> 24) != 0 { v } else { data.dye_texture(v) };
    let skin = int(lg_world::stats::SKIN_ID);
    let skin = if data.items.transform_skins.contains(&skin) { 0 } else { skin };
    format!("{name}|{}|{skin}|{}|{}", e.object_type, texture(int(lg_world::stats::TEX1)), texture(int(lg_world::stats::TEX2)))
}

/// A trade partner as saved ([`with_look`]): the name and, when seen, class, skin, tex1, tex2.
pub fn partner(from: &str) -> (&str, Option<[i32; 4]>) {
    let mut f = from.split('|');
    let name = f.next().unwrap_or("");
    let v: Vec<i32> = f.filter_map(|x| x.parse().ok()).collect();
    (name, (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]]))
}

/// The exaltations' order in the game (dexterity, speed, vitality, wisdom, defense, attack, mana, life) as indexes
/// into [`STATS`].
pub const GAME_ORDER: [usize; 8] = [5, 4, 6, 7, 3, 2, 1, 0];

/// How much one pot of a stat gives (a greater one twice that).
pub fn per_pot(stat: usize) -> i32 {
    if stat < 2 { 5 } else { 1 }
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
    /// The stat pots each character carried at its last reading this run: per stat, plain and greater.
    carried: HashMap<i32, [[i32; 2]; 8]>,
    /// When each character last got items in a trade (pots come with it are the trade's, not the dungeon's).
    trade_at: HashMap<i32, i64>,
    /// How long each character was played as the Gobbler watched it (saved as "P" lines), and when it was last seen.
    played: HashMap<i32, i64>,
    last_at: HashMap<i32, i64>,
    /// The highest base each character's stats were marked at: a base never falls, so a reading below it (a
    /// live reading off while gear changes) and its way back up are no pots.
    best: HashMap<(i32, usize), i32>,
}

/// Readings further apart than this are not counted as play between them (the app or the game was closed).
const PLAY_GAP_MS: i64 = 30_000;

/// Pots come into the inventory this soon after a trade are the trade's.
const TRADE_MS: i64 = 15_000;

impl Levelling {
    pub fn load(dir: &std::path::Path) -> Levelling {
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
        let read: Vec<Mark> = text.lines().filter_map(Mark::parse).collect();
        let n = read.len();
        // a stat marked rising to no more than it had been: no pot (dropped, the file rewritten without it)
        let mut best: HashMap<(i32, usize), i32> = HashMap::new();
        let marks: Vec<Mark> = read
            .into_iter()
            .filter(|m| match m.kind {
                Kind::Stat(s, _, to, _) => {
                    let b = best.entry((m.char_id, s)).or_insert(i32::MIN);
                    let new = to > *b;
                    *b = (*b).max(to);
                    new
                }
                _ => true,
            })
            .collect();
        let dirty = marks.len() != n;
        let mut played: HashMap<i32, i64> = HashMap::new();
        for m in &marks {
            let e = played.entry(m.char_id).or_insert(0);
            *e = (*e).max(m.played);
        }
        // "ch,P,ms": a character's time played
        for l in text.lines() {
            let f: Vec<&str> = l.trim().split(',').collect();
            if let [ch, "P", ms] = f[..]
                && let (Ok(ch), Ok(ms)) = (ch.parse::<i32>(), ms.parse::<i64>())
            {
                let e = played.entry(ch).or_insert(0);
                *e = (*e).max(ms);
            }
        }
        Levelling { marks, played, best, dirty, ..Default::default() }
    }

    /// How long a character was played as the Gobbler watched it.
    pub fn played_of(&self, char_id: i32) -> i64 {
        self.played.get(&char_id).copied().unwrap_or(0)
    }

    /// An item used (yours): a stat pot is remembered, for the rise it brings to tell a greater one.
    pub fn used(&mut self, data: &GameData, item: i32, fame: i64, now: i64) {
        if let Some((s, greater)) = pot(data, item) {
            crate::applog::line("levelling", &format!("used a {}pot of {}", if greater { "greater " } else { "" }, STATS[s]));
            self.used.push((now, s, greater, fame));
        }
    }

    /// A reading of the character played: its level, base stats and fame, and the place it is in (a level reached
    /// keeps it, the stage it was reached at).
    pub fn seen(&mut self, char_id: i32, level: i32, base: [i32; 8], fame: i64, place: &str, now: i64) {
        self.used.retain(|u| now - u.0 <= USED_MS);
        if level <= 0 {
            return;
        }
        if let Some(t) = self.last_at.insert(char_id, now)
            && now > t
            && now - t <= PLAY_GAP_MS
        {
            let e = self.played.entry(char_id).or_insert(0);
            // saved about once a minute
            if (*e + now - t) / 60_000 != *e / 60_000 {
                self.dirty = true;
            }
            *e += now - t;
        }
        let first = !self.last.contains_key(&char_id);
        if first {
            crate::applog::line("levelling", &format!("watching character {char_id}: level {level}, base stats {base:?}"));
        }
        let prev = self.last.get(&char_id).copied();
        // kept at the highest each stat was read at: a dip (gear changing) is no fall, its way back no rise
        let kept: [i32; 8] = std::array::from_fn(|s| prev.map_or(base[s], |(_, b)| b[s].max(base[s])));
        self.last.insert(char_id, (level, kept));
        if let Some((was, before)) = prev {
            let before: [i32; 8] = std::array::from_fn(|s| before[s].max(self.best.get(&(char_id, s)).copied().unwrap_or(i32::MIN)));
            if level > was {
                crate::applog::line("levelling", &format!("character {char_id}: level {was} -> {level}"));
                self.marks.push(Mark {
                    at: now,
                    char_id,
                    fame,
                    kind: Kind::Level(level),
                    from: place.to_string(),
                    played: self.played_of(char_id),
                });
                self.dirty = true;
                // pots drunk just before: their share of the rise (the rest is the level's)
                for (s, (&b, &n)) in before.iter().zip(base.iter()).enumerate() {
                    let mine: Vec<_> = self.used.iter().filter(|u| u.1 == s).copied().collect();
                    if mine.is_empty() || n <= b {
                        continue;
                    }
                    let greater = mine.iter().filter(|u| u.2).count() as i32;
                    let units = (mine.len() as i32 + greater) * per_pot(s);
                    let to = b + units.min(n - b);
                    self.best.insert((char_id, s), to.max(n));
                    crate::applog::line("levelling", &format!("character {char_id}: {} {b} -> {to} (pots, with the level-up)", STATS[s]));
                    self.used.retain(|u| u.1 != s);
                    self.marks.push(Mark {
                        at: mine[0].0,
                        char_id,
                        fame: mine[0].3,
                        kind: Kind::Stat(s, b, to, greater),
                        from: String::new(),
                        played: self.played_of(char_id),
                    });
                }
            } else if level == was {
                for (s, (&b, &n)) in before.iter().zip(base.iter()).enumerate() {
                    if n > b {
                        self.best.insert((char_id, s), n);
                        crate::applog::line("levelling", &format!("character {char_id}: {} {b} -> {n} at {fame} fame", STATS[s]));
                        let greater = self.used.iter().filter(|u| u.1 == s && u.2).count() as i32;
                        // marked where the first of its pots was drunk, when the rise shows up later
                        let (at, fame) = self.used.iter().find(|u| u.1 == s).map_or((now, fame), |u| (u.0, u.3));
                        self.used.retain(|u| u.1 != s);
                        self.marks.push(Mark {
                            at,
                            char_id,
                            fame,
                            kind: Kind::Stat(s, b, n, greater),
                            from: String::new(),
                            played: self.played_of(char_id),
                        });
                        self.dirty = true;
                    }
                }
            }
        }
    }

    /// The stat pots a character carries now (items in its inventory and backpack) and the dungeon it is in (None
    /// in the realm's hubs, the vault...): pots come in there, not from a trade, are got in that dungeon.
    pub fn carried(&mut self, data: &GameData, char_id: i32, items: &[i32], dungeon: Option<&str>, fame: i64, now: i64) {
        let mut n = [[0; 2]; 8];
        for &i in items {
            if let Some((s, greater)) = pot(data, i) {
                n[s][usize::from(greater)] += 1;
            }
        }
        let before = self.carried.insert(char_id, n);
        let (Some(before), Some(place)) = (before, dungeon) else { return };
        if self.trade_at.get(&char_id).is_some_and(|t| now - t <= TRADE_MS) {
            return;
        }
        for s in 0..8 {
            let (plain, greater) = ((n[s][0] - before[s][0]).max(0), (n[s][1] - before[s][1]).max(0));
            if plain + greater > 0 {
                crate::applog::line("levelling", &format!("character {char_id}: got {} pots of {} in {place}", plain + greater, STATS[s]));
                let kind = Kind::Got(s, plain + greater, greater);
                self.marks.push(Mark { at: now, char_id, fame, kind, from: place.to_string(), played: self.played_of(char_id) });
                self.dirty = true;
            }
        }
    }

    /// The exaltation progress of the class of the character played went up (the game's order: dexterity, speed,
    /// vitality, wisdom, defense, attack, mana, life): each exaltation gained a mark, with the dungeon it was in.
    pub fn exalted(&mut self, char_id: i32, before: &[i32], after: &[i32], place: &str, fame: i64, now: i64) {
        for (i, (&b, &a)) in before.iter().zip(after).enumerate().take(8) {
            let (was, now_level) = (crate::exalt_store::level(b), crate::exalt_store::level(a));
            for l in was + 1..=now_level {
                crate::applog::line("levelling", &format!("character {char_id}: {} exaltation {l} in {place}", STATS[GAME_ORDER[i]]));
                let played = self.played_of(char_id);
                self.marks.push(Mark { at: now, char_id, fame, kind: Kind::Exalt(GAME_ORDER[i], l), from: place.to_string(), played });
                self.dirty = true;
            }
        }
    }

    /// A trade went through: the items got in it, from whom.
    pub fn traded(&mut self, data: &GameData, char_id: i32, got: &[i32], partner: &str, fame: i64, now: i64) {
        self.trade_at.insert(char_id, now);
        let mut n = [(0, 0); 8];
        for &i in got {
            if let Some((s, greater)) = pot(data, i) {
                n[s].0 += 1;
                n[s].1 += i32::from(greater);
            }
        }
        for (s, &(k, g)) in n.iter().enumerate().filter(|(_, k)| k.0 > 0) {
            self.marks.push(Mark {
                at: now,
                char_id,
                fame,
                kind: Kind::Traded(s, k, g),
                from: partner.to_string(),
                played: self.played_of(char_id),
            });
            self.dirty = true;
        }
    }

    /// A character's marks, oldest first.
    pub fn of(&self, char_id: i32) -> impl Iterator<Item = &Mark> {
        self.marks.iter().filter(move |m| m.char_id == char_id)
    }

    /// Another PC's log (its file's lines): the marks it has that this one lacks are added, and each character's
    /// time played is the longer one.
    pub fn merge_lines(&mut self, lines: &[String]) -> bool {
        let mut own: std::collections::HashSet<String> = self.marks.iter().map(Mark::line).collect();
        let mut changed = false;
        for l in lines {
            let f: Vec<&str> = l.trim().split(',').collect();
            if let [ch, "P", ms] = f[..] {
                if let (Ok(ch), Ok(ms)) = (ch.parse::<i32>(), ms.parse::<i64>()) {
                    let e = self.played.entry(ch).or_insert(0);
                    if ms > *e {
                        *e = ms;
                        changed = true;
                    }
                }
                continue;
            }
            let Some(m) = Mark::parse(l) else { continue };
            if !own.insert(m.line()) {
                continue;
            }
            if let Kind::Stat(s, _, to, _) = m.kind {
                let b = self.best.entry((m.char_id, s)).or_insert(i32::MIN);
                *b = (*b).max(to);
            }
            self.marks.push(m);
            changed = true;
        }
        if changed {
            self.marks.sort_by_key(|m| m.at);
            self.dirty = true;
        }
        changed
    }

    pub fn lines(&self, end: &str) -> String {
        let mut out: String = self.marks.iter().map(|m| format!("{}{end}", m.line())).collect();
        let mut chars: Vec<(&i32, &i64)> = self.played.iter().collect();
        chars.sort();
        for (ch, ms) in chars {
            out.push_str(&format!("{ch},P,{ms}{end}"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_read_back() {
        for (kind, from) in [
            (Kind::Level(20), "Pirate Cave"),
            (Kind::Stat(2, 50, 52, 1), ""),
            (Kind::Traded(7, 3, 1), "SomePlayer"),
            (Kind::Got(4, 2, 1), "Lost Halls"),
            (Kind::Exalt(2, 3), "The Shatters"),
        ] {
            let m = Mark { at: 1_700_000_000_000, char_id: 42, fame: 1234, kind, from: from.to_string(), played: 90_000 };
            assert_eq!(Mark::parse(&m.line()), Some(m));
        }
        // a trade from before the partner's name
        assert_eq!(Mark::parse("1,2,3,T,7,3,1").map(|m| m.from), Some(String::new()));
        assert_eq!(Mark::parse("1,2,3,S,9,1,2"), None);
        // a line from before the greater pots' count
        assert_eq!(Mark::parse("1,2,3,S,2,1,2").map(|m| m.kind), Some(Kind::Stat(2, 1, 2, 0)));
    }

    #[test]
    fn a_dip_and_its_way_back_are_no_pots() {
        let mut l = Levelling::default();
        let mut b = [700, 300, 60, 60, 60, 60, 60, 60];
        l.seen(1, 20, b, 3000, "", 0);
        // gear changing: wisdom read low, then back
        b[7] = 41;
        l.seen(1, 20, b, 3000, "", 5);
        b[7] = 60;
        l.seen(1, 20, b, 3001, "", 10);
        assert!(l.marks.is_empty());
        // and in a file from before: dropped on reading it
        let dir = std::env::temp_dir().join(format!("lg-levelling-dip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE), "1,7,10,S,7,59,60,0\n2,7,20,S,7,41,60,0\n3,7,30,S,7,57,60,0\n").unwrap();
        let l = Levelling::load(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(l.marks.len(), 1);
        assert!(l.dirty);
    }

    #[test]
    fn pots_are_rises_without_a_level_up() {
        let mut l = Levelling::default();
        let mut b = [100, 100, 20, 0, 20, 20, 20, 20];
        l.seen(1, 19, b, 10, "", 0);
        // the level-up raises stats: no pots
        b[2] += 2;
        b[0] += 30;
        l.seen(1, 20, b, 12, "", 5);
        // a pot of attack and one of life
        b[2] += 1;
        b[0] += 5;
        l.seen(1, 20, b, 15, "", 10);
        let kinds: Vec<Kind> = l.of(1).map(|m| m.kind).collect();
        assert_eq!(kinds, vec![Kind::Level(20), Kind::Stat(0, 130, 135, 0), Kind::Stat(2, 22, 23, 0)]);
        assert!(l.of(1).all(|m| m.fame >= 12));
        // a greater pot of attack used just before its rise (the stat as remembered, the game data not needed)
        // its rise shows up two minutes later: still the greater pot, marked where it was drunk
        l.used.push((12, 2, true, 15));
        b[2] += 2;
        l.seen(1, 20, b, 16, "", 120_012);
        assert_eq!(l.of(1).last().map(|m| (m.kind, m.fame, m.at)), Some((Kind::Stat(2, 23, 25, 1), 15, 12)));
        assert!(l.used.is_empty());
        // a pot of dexterity drunk, then a level-up raising dexterity by 3: one is the pot's
        l.seen(2, 3, b, 0, "", 0);
        l.used.push((1, 5, false, 0));
        b[5] += 3;
        l.seen(2, 4, b, 0, "", 5);
        let kinds: Vec<Kind> = l.of(2).map(|m| m.kind).collect();
        assert_eq!(kinds, vec![Kind::Level(4), Kind::Stat(5, 20, 21, 0)]);
    }
}
