//! Dupes and cheaters, as far as the records tell.
//!
//! Dupes: a key that was copied opens the same dungeon with the same modifiers each time. Two visits of the same
//! dungeon in a row (other dungeons in between don't break the row) with the same modifiers are a potential dupe;
//! three or more in a row, a dupe.
//!
//! Cheaters: the god mode rule of the damage table (real damage dealt, 2 % or more of a boss fight of 10 s or longer,
//! but under 100 taken). One fight proves little, so a player is a potential cheater once it held in three of the
//! dungeons they were seen in, and a cheater once it held in five of them in a row.

use crate::dps_history::{Boss, PlayerRow, Run};
use crate::dungeon_visits::Visit;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Potential,
    Sure,
}

const DAY_MS: i64 = 86_400_000;
/// How far back "the last week" reaches.
pub const WEEK_MS: i64 = 7 * DAY_MS;

/// A visit's modifiers as compared: sorted (the grade left out).
fn key(v: &Visit) -> Vec<&str> {
    let mut k: Vec<&str> = v.modifiers.iter().map(String::as_str).filter(|m| !m.starts_with('|')).collect();
    k.sort_unstable();
    k
}

/// Each visit that looks duped, by its start: the same dungeon with the same modifiers as the visit of that dungeon
/// before or after it. Visits without modifiers known count as different from any.
pub fn dupes(visits: &[Visit]) -> HashMap<i64, Level> {
    let mut by_dungeon: HashMap<&str, Vec<&Visit>> = HashMap::new();
    for v in visits.iter().filter(|v| !v.hidden) {
        by_dungeon.entry(v.dungeon.as_str()).or_default().push(v);
    }
    let mut out = HashMap::new();
    for list in by_dungeon.values_mut() {
        list.sort_by_key(|v| v.start);
        let mut i = 0;
        while i < list.len() {
            let k = key(list[i]);
            let mut j = i + 1;
            while !k.is_empty() && j < list.len() && key(list[j]) == k {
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

/// The damage table's god mode rule: real damage dealt (2 % or more of a fight of 10 s or longer) but under 100
/// taken. Never you.
pub fn god_mode(b: &Boss, p: &PlayerRow) -> bool {
    let total: i64 = b.players.iter().map(|x| i64::from(x.damage)).sum();
    let share = if total == 0 { 0.0 } else { 100.0 * f64::from(p.damage) / total as f64 };
    !p.me && b.fight_ms >= 10_000 && share >= 2.0 && (0..100).contains(&p.taken)
}

/// A player as the records judge them: their level, and the start of the last run the rule held in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suspect {
    pub level: Level,
    pub last: i64,
}

/// Every player the rule makes a suspect of (by name, lowercase), over the runs given (any order). A run counts
/// for a player when they were in one of its boss fights of 10 s or longer; the rule held in it when it held in any.
pub fn cheaters(runs: &[Run]) -> HashMap<String, Suspect> {
    let mut sorted: Vec<&Run> = runs.iter().filter(|r| !r.hidden && !r.guild_hall).collect();
    sorted.sort_by_key(|r| r.start);
    // per player: the runs they counted in, oldest first (start, the rule held)
    let mut seen: HashMap<String, Vec<(i64, bool)>> = HashMap::new();
    for r in sorted {
        let m = r.merged();
        let mut held: HashMap<String, bool> = HashMap::new();
        for b in m.bosses.iter().filter(|b| b.fight_ms >= 10_000) {
            for p in b.players.iter().filter(|p| !p.me) {
                *held.entry(p.name.to_lowercase()).or_default() |= god_mode(b, p);
            }
        }
        for (name, h) in held {
            seen.entry(name).or_default().push((r.start, h));
        }
    }
    let mut out = HashMap::new();
    for (name, list) in seen {
        let held: Vec<i64> = list.iter().filter(|(_, h)| *h).map(|(t, _)| *t).collect();
        if held.len() < 3 {
            continue;
        }
        let (mut row, mut best) = (0, 0);
        for (_, h) in &list {
            row = if *h { row + 1 } else { 0 };
            best = best.max(row);
        }
        let level = if best >= 5 { Level::Sure } else { Level::Potential };
        out.insert(name, Suspect { level, last: *held.last().unwrap_or(&0) });
    }
    out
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
            visit("Pirate Cave", 1, &["A"]),
            visit("Ice Citadel", 2, &["X", "Y"]),
            visit("Pirate Cave", 3, &["B"]),
            visit("Ice Citadel", 4, &["Y", "X"]),
            visit("Ice Citadel", 5, &["X", "Y", "|S"]),
            visit("Pirate Cave", 6, &["B"]),
        ];
        let d = dupes(&v);
        assert_eq!(d.get(&2), Some(&Level::Sure));
        assert_eq!(d.get(&4), Some(&Level::Sure));
        assert_eq!(d.get(&5), Some(&Level::Sure));
        assert_eq!(d.get(&1), None);
        assert_eq!(d.get(&3), Some(&Level::Potential));
        assert_eq!(d.get(&6), Some(&Level::Potential));
        // no modifiers known: never alike
        assert!(dupes(&[visit("Pirate Cave", 1, &[]), visit("Pirate Cave", 2, &[])]).is_empty());
    }

    fn run(start: i64, god: bool) -> Run {
        let p = |name: &str, damage, taken, me| PlayerRow {
            name: name.into(),
            class_type: 0,
            damage,
            taken,
            died: false,
            me,
            guild: None,
            skin: 0,
            tex1: 0,
            tex2: 0,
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
                players: vec![p("Me", 500, 300, true), p("Sus", 500, if god { 0 } else { 400 }, false)],
            }],
        }
    }

    #[test]
    fn three_runs_potential_five_in_a_row_sure() {
        let runs: Vec<Run> = [true, false, true, true].iter().enumerate().map(|(i, g)| run(i as i64, *g)).collect();
        assert_eq!(cheaters(&runs).get("sus").map(|s| s.level), Some(Level::Potential));
        let runs: Vec<Run> = [true, true].iter().enumerate().map(|(i, g)| run(i as i64, *g)).collect();
        assert!(cheaters(&runs).is_empty(), "two are not enough");
        let runs: Vec<Run> = (0..5).map(|i| run(i, true)).collect();
        assert_eq!(cheaters(&runs).get("sus").map(|s| s.level), Some(Level::Sure));
        assert!(!cheaters(&runs).contains_key("me"));
    }
}
