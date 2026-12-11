//! Dupes and cheaters, as far as the records tell.
//!
//! Dupes: a key that was copied opens the same dungeon with the same modifiers each time. Two visits of the same
//! dungeon in a row (other dungeons in between don't break the row) with the same modifiers are a potential dupe;
//! three or more in a row, a dupe.
//!
//! Cheaters: the god mode rule of the damage table, per boss fight: real damage dealt (2 % or more of a fight of 10 s
//! or longer), but hit 3 times or fewer, or under 100 taken (either is enough). A player is a potential cheater in a
//! fight it holds in, and in the lists once it held in any of their fights. A cheater: no damage taken at all in five sniffed dungeons in a row (of those they
//! dealt damage in); a dungeon in between where they took any breaks the row.

use crate::dps_history::{Boss, PlayerRow, Run};
use crate::dungeon_visits::Visit;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Potential,
    Sure,
}

const DAY_MS: i64 = 86_400_000;
/// How far back "the last week" reaches.
pub const WEEK_MS: i64 = 7 * DAY_MS;

/// How many modifiers a key needs (after the event modifiers are left out) to be compared at all: one alone is too
/// common to tell a dupe, and an event can put a rollable one on every key (Found Treasure!).
const MIN_MODS: usize = 2;

/// A visit's modifiers as compared: sorted, the grade and the event modifiers (`events`: those a key can not roll,
/// the same on every key while the event runs) left out; empty (never alike) with fewer than MIN_MODS left.
fn key<'a>(v: &'a Visit, events: &HashSet<String>) -> Vec<&'a str> {
    let mut k: Vec<&str> = v.modifiers.iter().map(String::as_str).filter(|m| !m.starts_with('|') && !events.contains(*m)).collect();
    if k.len() < MIN_MODS {
        return Vec::new();
    }
    k.sort_unstable();
    k
}

/// Each visit that looks duped, by its start: the same dungeon with the same modifiers as the visit of that dungeon
/// before or after it. Visits without modifiers known count as different from any.
pub fn dupes(visits: &[Visit], events: &HashSet<String>) -> HashMap<i64, Level> {
    let mut by_dungeon: HashMap<&str, Vec<&Visit>> = HashMap::new();
    for v in visits.iter().filter(|v| !v.hidden) {
        by_dungeon.entry(v.dungeon.as_str()).or_default().push(v);
    }
    let mut out = HashMap::new();
    for list in by_dungeon.values_mut() {
        list.sort_by_key(|v| v.start);
        let mut i = 0;
        while i < list.len() {
            let k = key(list[i], events);
            let mut j = i + 1;
            while !k.is_empty() && j < list.len() && key(list[j], events) == k {
                j += 1;
            }
            let n = j - i;
            if n >= 2 {
                let level = if n >= 3 { Level::Sure } else { Level::Potential };
                for v in &list[i..j] {
                    out.insert(v.start, level);
                }
            }
            i = j;
        }
    }
    out
}

/// How many visits of a dungeon in a row with the same modifiers, the one entered included, sound the dupe alert.
pub const ALERT_ROW: usize = 3;

/// What entering a dungeon tells when its modifiers are those of the visits of it before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DupeOnEntry {
    /// How many visits of it in a row have these modifiers, this one included (2: a potential dupe, 3+: a dupe).
    pub in_a_row: usize,
    /// How many times you did this dungeon before (the visits kept).
    pub done: usize,
}

/// The dungeon just entered against the visits of it before: alike when its modifiers are those of the last one.
pub fn dupe_on_entry(visits: &[Visit], entered: &Visit, events: &HashSet<String>) -> Option<DupeOnEntry> {
    let k = key(entered, events);
    if k.is_empty() {
        return None;
    }
    let mut before: Vec<&Visit> = visits.iter().filter(|v| !v.hidden && v.dungeon == entered.dungeon && v.start < entered.start).collect();
    before.sort_by_key(|v| v.start);
    let alike = before.iter().rev().take_while(|v| key(v, events) == k).count();
    (alike > 0).then_some(DupeOnEntry { in_a_row: alike + 1, done: before.len() })
}

/// The god mode rule holds for players hit at most this many times in a fight.
const MAX_HITS: i32 = 3;

/// How many sniffed dungeons in a row without a hit taken make a cheater.
const SURE_ROW: usize = 5;

/// The damage table's god mode rule for one player in one boss fight: real damage dealt (2 % or more of a fight of
/// 10 s or longer), but hit 3 times or fewer, or under 100 taken (either is enough; a fight whose hits were not kept
/// goes by the damage taken alone). Never you.
pub fn god_mode(b: &Boss, p: &PlayerRow) -> bool {
    let total: i64 = b.players.iter().map(|x| i64::from(x.damage)).sum();
    let share = if total == 0 { 0.0 } else { 100.0 * f64::from(p.damage) / total as f64 };
    !p.me && b.fight_ms >= 10_000 && share >= 2.0 && ((0..100).contains(&p.taken) || p.hits.is_some_and(|h| h <= MAX_HITS))
}

/// A player as the records judge them: their level, the start of the last run a rule held in, their name as last
/// seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suspect {
    pub level: Level,
    pub last: i64,
    pub name: String,
    /// When they became this: their first god mode fight, the run their row of hitless runs reached its length, or
    /// (reported) the later of the first report and the first run with them.
    pub since: i64,
    /// Reported as a cheater by a member of your Gobbler server.
    pub reported: bool,
}

/// Every player the rules make a suspect of (by name, lowercase), over the runs given (any order). A run counts
/// for a player when they were in one of its boss fights of 10 s or longer: the god mode rule held in it when it
/// held in any, and they took nothing in it when they took 0 in all of them (and dealt some damage).
pub fn cheaters(runs: &[Run]) -> HashMap<String, Suspect> {
    let mut sorted: Vec<&Run> = runs.iter().filter(|r| !r.hidden && !r.guild_hall).collect();
    sorted.sort_by_key(|r| r.start);
    // per player: the runs they counted in, oldest first
    struct Seen {
        start: i64,
        name: String,
        god: bool,
        taken: i64,
        dealt: i64,
    }
    let mut seen: HashMap<String, Vec<Seen>> = HashMap::new();
    for r in sorted {
        let m = r.merged();
        let mut here: HashMap<String, Seen> = HashMap::new();
        for b in m.bosses.iter().filter(|b| b.fight_ms >= 10_000) {
            for p in b.players.iter().filter(|p| !p.me) {
                let s = here.entry(p.name.to_lowercase()).or_insert(Seen {
                    start: r.start,
                    name: p.name.clone(),
                    god: false,
                    taken: 0,
                    dealt: 0,
                });
                s.god |= god_mode(b, p);
                s.taken += i64::from(p.taken.max(0));
                s.dealt += i64::from(p.damage);
            }
        }
        for (name, s) in here {
            seen.entry(name).or_default().push(s);
        }
    }
    let mut out = HashMap::new();
    for (name, list) in seen {
        let held = list.iter().filter(|s| s.god).count();
        // the longest row of runs without a hit taken; a run with a hit breaks it, one without damage dealt is skipped
        let (mut row, mut best, mut last_zero, mut sure_at) = (0, 0, 0, 0);
        for s in &list {
            if s.taken > 0 {
                row = 0;
            } else if s.dealt > 0 {
                row += 1;
                best = best.max(row);
                last_zero = s.start;
                if row == SURE_ROW && sure_at == 0 {
                    sure_at = s.start;
                }
            }
        }
        let level = if best >= SURE_ROW {
            Level::Sure
        } else if held >= 1 {
            Level::Potential
        } else {
            continue;
        };
        let last_god = list.iter().filter(|s| s.god).map(|s| s.start).max().unwrap_or(0);
        let shown = list.last().map_or_else(|| name.clone(), |s| s.name.clone());
        let first_god = list.iter().filter(|s| s.god).map(|s| s.start).min().unwrap_or(0);
        let since = if level == Level::Sure { sure_at } else { first_god };
        let last = last_god.max(if best >= SURE_ROW { last_zero } else { 0 });
        out.insert(name, Suspect { level, last, name: shown, since, reported: false });
    }
    out
}

/// The players reported as cheaters by your server's members (lower-case name: when first reported) made cheaters
/// wherever you were in a run with them: their last run with you and, as when they became one, the later of the
/// first report and the first run with them.
pub fn with_reported(suspects: &mut HashMap<String, Suspect>, runs: &[Run], reported: &HashMap<String, i64>) {
    if reported.is_empty() {
        return;
    }
    // per reported player: the first and the last run with them, and their name as shown
    let mut seen: HashMap<String, (i64, i64, String)> = HashMap::new();
    for r in runs.iter().filter(|r| !r.hidden && !r.guild_hall) {
        for p in r.bosses.iter().flat_map(|b| &b.players).filter(|p| !p.me) {
            let key = p.name.to_lowercase();
            if !reported.contains_key(&key) {
                continue;
            }
            let e = seen.entry(key).or_insert((r.start, r.start, p.name.clone()));
            e.0 = e.0.min(r.start);
            if r.start >= e.1 {
                (e.1, e.2) = (r.start, p.name.clone());
            }
        }
    }
    for (key, (first, last, name)) in seen {
        let since = first.max(reported[&key]);
        let s = suspects.entry(key).or_insert(Suspect { level: Level::Sure, last, name, since, reported: true });
        if s.level != Level::Sure {
            s.since = since; // a cheater only now
        } else {
            s.since = s.since.min(since);
        }
        (s.level, s.reported, s.last) = (Level::Sure, true, s.last.max(last));
    }
}

/// How many of each level: (potential, sure).
pub fn counts<'a>(levels: impl IntoIterator<Item = &'a Level>) -> (usize, usize) {
    levels.into_iter().fold((0, 0), |(p, s), l| if *l == Level::Sure { (p, s + 1) } else { (p + 1, s) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visit(dungeon: &str, start: i64, mods: &[&str]) -> Visit {
        let mut v = Visit::new(dungeon, start);
        v.modifiers = mods.iter().map(|m| m.to_string()).collect();
        v
    }

    #[test]
    fn same_dungeon_same_modifiers_in_a_row() {
        // p i p i i p: the three i's alike (other dungeons in between don't break the row), two of the p's alike
        let v = vec![
            visit("Pirate Cave", 1, &["A", "C"]),
            visit("Ice Citadel", 2, &["X", "Y"]),
            visit("Pirate Cave", 3, &["B", "C"]),
            visit("Ice Citadel", 4, &["Y", "X"]),
            visit("Ice Citadel", 5, &["X", "Y", "|S"]),
            visit("Pirate Cave", 6, &["C", "B"]),
        ];
        let d = dupes(&v, &HashSet::new());
        assert_eq!(d.get(&2), Some(&Level::Sure));
        assert_eq!(d.get(&4), Some(&Level::Sure));
        assert_eq!(d.get(&5), Some(&Level::Sure));
        assert_eq!(d.get(&1), None);
        assert_eq!(d.get(&3), Some(&Level::Potential));
        assert_eq!(d.get(&6), Some(&Level::Potential));
        // no modifiers known, or only one (an event can put the same on every key): never alike
        assert!(dupes(&[visit("Pirate Cave", 1, &[]), visit("Pirate Cave", 2, &[])], &HashSet::new()).is_empty());
        let one = [visit("Davy Jones' Locker", 1, &["FOOUNDTREASURE"]), visit("Davy Jones' Locker", 2, &["FOOUNDTREASURE"])];
        assert!(dupes(&one, &HashSet::new()).is_empty());
    }

    #[test]
    fn entering_a_dungeon_with_the_last_ones_modifiers() {
        let v = vec![
            visit("Ice Citadel", 1, &["Y"]),
            visit("Ice Citadel", 2, &["X", "Y"]),
            visit("Pirate Cave", 3, &["X", "Y"]),
            visit("Ice Citadel", 4, &["Y", "X"]),
        ];
        assert_eq!(
            dupe_on_entry(&v, &visit("Ice Citadel", 5, &["X", "Y", "|S"]), &HashSet::new()),
            Some(DupeOnEntry { in_a_row: 3, done: 3 })
        );
        assert_eq!(dupe_on_entry(&v, &visit("Pirate Cave", 5, &["X", "Y"]), &HashSet::new()), Some(DupeOnEntry { in_a_row: 2, done: 1 }));
        assert_eq!(dupe_on_entry(&v, &visit("Ice Citadel", 5, &["Z"]), &HashSet::new()), None);
        assert_eq!(dupe_on_entry(&v, &visit("Ice Citadel", 5, &[]), &HashSet::new()), None);
        // an event's modifier is left out: alike by the rest, and with nothing else not alike at all
        let events: HashSet<String> = ["REMNANT".to_string()].into();
        let w = vec![visit("Pirate Cave", 1, &["REMNANT", "X", "Z"]), visit("Pirate Cave", 2, &["Z", "X"])];
        assert_eq!(dupe_on_entry(&w, &visit("Pirate Cave", 3, &["X", "REMNANT", "Z"]), &events).map(|d| d.in_a_row), Some(3));
        let only = vec![visit("Pirate Cave", 1, &["REMNANT"]), visit("Pirate Cave", 2, &["REMNANT"])];
        assert_eq!(dupe_on_entry(&only, &visit("Pirate Cave", 3, &["REMNANT"]), &events), None);
        assert!(dupes(&only, &events).is_empty());
    }

    #[test]
    fn reported_players_are_cheaters_where_you_met_them() {
        // Sus took hits (no rule holds); reported at 15 after runs at 10 and 20; Ghost reported but never met
        let runs = vec![run(10, 300), run(20, 300)];
        let mut all = cheaters(&runs);
        assert!(!all.contains_key("sus"));
        let reported: HashMap<String, i64> = [("sus".to_string(), 15), ("ghost".to_string(), 1)].into();
        with_reported(&mut all, &runs, &reported);
        let s = &all["sus"];
        assert_eq!((s.level, s.reported, s.last, s.since), (Level::Sure, true, 20, 15));
        assert!(!all.contains_key("ghost"));
    }

    fn run(start: i64, taken: i32) -> Run {
        let p = |name: &str, damage, taken: i32, me| PlayerRow {
            name: name.into(),
            class_type: 0,
            damage,
            taken,
            // a hit for every 30 taken (at least one when any)
            hits: Some(if taken > 0 { (taken / 30).max(1) } else { 0 }),
            died: false,
            me,
            guild: None,
            skin: 0,
            tex1: 0,
            tex2: 0,
            shared: false,
        };
        Run {
            dungeon: "D".into(),
            start,
            duration_ms: 60_000,
            guild_hall: false,
            hidden: false,
            bosses: vec![Boss {
                name: Some("Boss".into()),
                id: 1,
                object_type: 1,
                loadout: None,
                max_hp: 1000,
                end_hp: 0,
                fight_ms: 20_000,
                fight_start: start,
                players: vec![p("Me", 500, 300, true), p("Sus", 500, taken, false)],
            }],
        }
    }

    #[test]
    fn one_god_mode_fight_potential_five_without_a_hit_in_a_row_sure() {
        // taken: under 100 makes the god mode rule hold; 0 is no hit at all
        let of = |taken: &[i32]| -> Vec<Run> { taken.iter().enumerate().map(|(i, t)| run(i as i64, *t)).collect() };
        let level = |runs: &[Run]| cheaters(runs).get("sus").map(|s| s.level);
        assert_eq!(level(&of(&[50, 400, 50, 50])), Some(Level::Potential));
        assert_eq!(level(&of(&[400, 50])), Some(Level::Potential), "one fight is enough");
        assert_eq!(level(&of(&[400, 400])), None);
        assert_eq!(level(&of(&[0, 0, 0, 0, 0])), Some(Level::Sure));
        // four in a row are not enough: the god mode rule still makes them a potential one
        assert_eq!(level(&of(&[0, 0, 0, 0])), Some(Level::Potential));
        // a hit in between breaks the row
        assert_eq!(level(&of(&[0, 0, 0, 5, 0, 0])), Some(Level::Potential));
        assert_eq!(level(&of(&[0, 0, 400, 0, 0, 0, 0, 400])), Some(Level::Potential));
        assert_eq!(level(&of(&[400, 0, 0, 0, 0, 0, 400])), Some(Level::Sure));
        assert!(!cheaters(&of(&[0, 0, 0, 0, 0])).contains_key("me"));
    }

    #[test]
    fn god_mode_three_hits_or_fewer_or_under_100_taken() {
        let with = |taken: i32, hits: Option<i32>| {
            let mut r = run(0, taken);
            r.bosses[0].players[1].hits = hits;
            r
        };
        let held = |r: &Run| god_mode(&r.bosses[0], &r.bosses[0].players[1]);
        assert!(held(&with(0, Some(0))));
        assert!(held(&with(45, Some(6))), "hit 6 times, but under 100 taken");
        assert!(held(&with(300, Some(3))), "300 taken, but in 3 hits");
        assert!(!held(&with(300, Some(4))), "100 or more taken in more than 3 hits");
        assert!(held(&with(50, None)), "hits not kept: the damage taken alone");
        assert!(!held(&with(300, None)));
        // a boss that left them alone and one that hit them: the first fight holds, the second not
        let mut r = run(0, 0);
        let mut second = r.bosses[0].clone();
        second.players[1].taken = 140;
        second.players[1].hits = Some(18);
        r.bosses.push(second);
        assert!(god_mode(&r.bosses[0], &r.bosses[0].players[1]) && !god_mode(&r.bosses[1], &r.bosses[1].players[1]));
    }
}
