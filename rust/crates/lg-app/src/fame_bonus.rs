//! The fame bonuses for completing every dungeon of a set on one character ("Dungeon Collection": Tunnel Rat, Hero of
//! the Nexus...), each character's progress on them from the dungeon counts its character list sends (and the
//! dungeons the app saw it clear since), and which of them the quest route takes in.

use std::collections::BTreeMap;

/// The setting holding the bonuses tracked on the quest route: their names, "|"-separated.
pub const KEY: &str = "trackedBonuses";

/// A set: its name, the dungeons it is for (in words), its bonus, each dungeon with its difficulty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Set {
    pub name: &'static str,
    pub group: &'static str,
    pub bonus: &'static str,
    pub dungeons: &'static [(&'static str, f64)],
}

/// Every set, as the game lists them.
pub const SETS: &[Set] = &[
    Set {
        name: "Tunnel Rat",
        group: "Wild Shadow era dungeons",
        bonus: "+7.5%, +3,000 Fame",
        dungeons: &[
            ("Pirate Cave", 1.0),
            ("Forbidden Jungle", 1.5),
            ("Spider Den", 1.5),
            ("Snake Pit", 2.5),
            ("Undead Lair", 3.5),
            ("Abyss of Demons", 4.0),
            ("Manor of the Immortals", 4.0),
            ("Oryx's Castle", 4.5),
            ("Oryx's Chamber", 4.5),
            ("Ocean Trench", 5.0),
            ("Tomb of the Ancients", 6.0),
            ("Wine Cellar", 6.0),
        ],
    },
    Set {
        name: "Explosive Journey",
        group: "Kabam era dungeons",
        bonus: "+7.5%, +3,000 Fame",
        dungeons: &[
            ("Cave of a Thousand Treasures", 2.5),
            ("Candyland Hunting Grounds", 3.5),
            ("Puppet Master's Theatre", 4.0),
            ("Mad Lab", 4.0),
            ("Haunted Cemetery", 4.5),
            ("Davy Jones' Locker", 5.0),
            ("Woodland Labyrinth", 5.5),
            ("The Crawling Depths", 5.5),
            ("Deadwater Docks", 5.5),
            ("Lair of Draconis", 6.0),
            ("Lair of Shaitan", 6.0),
            ("Ice Citadel", 7.0),
            ("The Shatters", 10.0),
        ],
    },
    Set {
        name: "Travel of the Decade",
        group: "Deca era dungeons",
        bonus: "+10%, +5,000 Fame",
        dungeons: &[
            ("The Hive", 2.0),
            ("Ancient Ruins", 3.0),
            ("Magic Woods", 3.0),
            ("Toxic Sewers", 4.0),
            ("Cursed Library", 4.0),
            ("Parasite Chambers", 5.5),
            ("Puppet Master's Encore", 5.5),
            ("Cnidarian Reef", 5.5),
            ("Sulfurous Wetlands", 6.0),
            ("Mountain Temple", 6.0),
            ("The Third Dimension", 6.0),
            ("Secluded Thicket", 6.5),
            ("High Tech Terror", 6.5),
            ("The Nest", 7.0),
            ("Cultist Hideout", 7.0),
            ("Spectral Penitentiary", 8.0),
            ("Lost Halls", 8.0),
            ("The Void", 8.5),
            ("Oryx's Sanctuary", 9.5),
        ],
    },
    Set {
        name: "First Steps",
        group: "Early game dungeons",
        bonus: "+2.5%, +100 Fame",
        dungeons: &[("Pirate Cave", 1.0), ("Forest Maze", 1.0), ("Forbidden Jungle", 1.5), ("Spider Den", 1.5), ("The Hive", 2.0)],
    },
    Set {
        name: "King of the Mountains",
        group: "Mountain dungeons",
        bonus: "+5%, +1,000 Fame",
        dungeons: &[
            ("Snake Pit", 2.5),
            ("Sprite World", 2.5),
            ("Ancient Ruins", 3.0),
            ("Magic Woods", 3.0),
            ("Undead Lair", 3.5),
            ("Puppet Master's Theatre", 4.0),
            ("Toxic Sewers", 4.0),
            ("Cursed Library", 4.0),
            ("Abyss of Demons", 4.0),
            ("Mad Lab", 4.0),
            ("Haunted Cemetery", 4.5),
            ("Sulfurous Wetlands", 6.0),
            ("Spectral Penitentiary", 8.0),
        ],
    },
    Set {
        name: "Conqueror of the Realm",
        group: "Encounter dungeons",
        bonus: "+10%, +4,000 Fame",
        dungeons: &[
            ("Ocean Trench", 5.0),
            ("Davy Jones' Locker", 5.0),
            ("Lair of Draconis", 6.0),
            ("Mountain Temple", 6.0),
            ("Tomb of the Ancients", 6.0),
            ("The Third Dimension", 6.0),
            ("The Nest", 7.0),
            ("Ice Citadel", 7.0),
            ("Fungal Cavern", 7.5),
            ("Crystal Cavern", 7.5),
            ("Kogbold Steamworks", 8.0),
            ("Lost Halls", 8.0),
            ("The Shatters", 10.0),
        ],
    },
    Set {
        name: "Enemy of the Court",
        group: "Court dungeons",
        bonus: "+7.5%, +3,000 Fame",
        dungeons: &[
            ("Puppet Master's Encore", 5.5),
            ("Cnidarian Reef", 5.5),
            ("Lair of Shaitan", 6.0),
            ("Secluded Thicket", 6.5),
            ("High Tech Terror", 6.5),
        ],
    },
    Set {
        name: "Epic Battles",
        group: "Epic dungeons",
        bonus: "+7.5%, +2,000 Fame",
        dungeons: &[
            ("Deadwater Docks", 5.5),
            ("Woodland Labyrinth", 5.5),
            ("The Crawling Depths", 5.5),
            ("Secluded Thicket", 6.5),
            ("The Nest", 7.0),
        ],
    },
    Set {
        name: "Far Out",
        group: "Alien dungeons",
        bonus: "+5%, +2,000 Fame",
        dungeons: &[("Malogia", 5.0), ("Untaris", 5.0), ("Katalund", 5.0), ("Forax", 5.0)],
    },
    Set {
        name: "Farther Out",
        group: "Neo Alien dungeons",
        bonus: "+7.5%, +3,000 Fame",
        dungeons: &[("Neo Malogia", 8.0), ("Neo Untaris", 8.0), ("Neo Katalund", 8.0), ("Neo Forax", 8.0)],
    },
    Set {
        name: "Hero of the Nexus",
        group: "Every \"standard\" dungeon",
        bonus: "+12.5%, +5,000 Fame",
        dungeons: &[
            ("Pirate Cave", 1.0),
            ("Forest Maze", 1.0),
            ("Forbidden Jungle", 1.5),
            ("Spider Den", 1.5),
            ("The Hive", 2.0),
            ("Snake Pit", 2.5),
            ("Sprite World", 2.5),
            ("Cave of a Thousand Treasures", 2.5),
            ("Ancient Ruins", 3.0),
            ("Magic Woods", 3.0),
            ("Undead Lair", 3.5),
            ("Candyland Hunting Grounds", 3.5),
            ("Puppet Master's Theatre", 4.0),
            ("Toxic Sewers", 4.0),
            ("Cursed Library", 4.0),
            ("Abyss of Demons", 4.0),
            ("Mad Lab", 4.0),
            ("Manor of the Immortals", 4.0),
            ("Haunted Cemetery", 4.5),
            ("Oryx's Chamber", 4.5),
            ("Oryx's Castle", 4.5),
            ("Ocean Trench", 5.0),
            ("Davy Jones' Locker", 5.0),
            ("Parasite Chambers", 5.5),
            ("Puppet Master's Encore", 5.5),
            ("Cnidarian Reef", 5.5),
            ("Deadwater Docks", 5.5),
            ("Woodland Labyrinth", 5.5),
            ("The Crawling Depths", 5.5),
            ("Sulfurous Wetlands", 6.0),
            ("Mountain Temple", 6.0),
            ("Lair of Draconis", 6.0),
            ("Tomb of the Ancients", 6.0),
            ("The Third Dimension", 6.0),
            ("Lair of Shaitan", 6.0),
            ("Wine Cellar", 6.0),
            ("Secluded Thicket", 6.5),
            ("High Tech Terror", 6.5),
            ("Ice Citadel", 7.0),
            ("The Nest", 7.0),
            ("Cultist Hideout", 7.0),
            ("Fungal Cavern", 7.5),
            ("Crystal Cavern", 7.5),
            ("Spectral Penitentiary", 8.0),
            ("Lost Halls", 8.0),
            ("Kogbold Steamworks", 8.0),
            ("The Void", 8.5),
            ("Oryx's Sanctuary", 9.5),
            ("The Shatters", 10.0),
        ],
    },
    Set {
        name: "Season's Beatins",
        group: "Every \"seasonal\" dungeon",
        bonus: "+12.5%, +5,000 Fame",
        dungeons: &[
            ("Rainbow Road", 0.0),
            ("Santa's Workshop", 0.0),
            ("Beachzone", 0.0),
            ("The Machine", 4.5),
            ("Battle for the Nexus", 5.0),
            ("Malogia", 5.0),
            ("Untaris", 5.0),
            ("Katalund", 5.0),
            ("Forax", 5.0),
            ("Belladonna's Garden", 5.5),
            ("Ice Tomb", 6.0),
            ("Mad God Mayhem", 6.0),
            ("Neo Malogia", 8.0),
            ("Neo Untaris", 8.0),
            ("Neo Katalund", 8.0),
            ("Neo Forax", 8.0),
        ],
    },
    Set {
        name: "Realm of the Mad God",
        group: "Every unlockable gameplay dungeon",
        bonus: "+25%, +10,000 Fame",
        dungeons: &[
            ("Rainbow Road", 0.0),
            ("Santa's Workshop", 0.0),
            ("Beachzone", 0.0),
            ("Pirate Cave", 1.0),
            ("Forest Maze", 1.0),
            ("Forbidden Jungle", 1.5),
            ("Spider Den", 1.5),
            ("The Hive", 2.0),
            ("Snake Pit", 2.5),
            ("Sprite World", 2.5),
            ("Cave of a Thousand Treasures", 2.5),
            ("Ancient Ruins", 3.0),
            ("Magic Woods", 3.0),
            ("Undead Lair", 3.5),
            ("Candyland Hunting Grounds", 3.5),
            ("Puppet Master's Theatre", 4.0),
            ("Toxic Sewers", 4.0),
            ("Cursed Library", 4.0),
            ("Abyss of Demons", 4.0),
            ("Mad Lab", 4.0),
            ("Manor of the Immortals", 4.0),
            ("The Machine", 4.5),
            ("Haunted Cemetery", 4.5),
            ("Oryx's Chamber", 4.5),
            ("Oryx's Castle", 4.5),
            ("Ocean Trench", 5.0),
            ("Davy Jones' Locker", 5.0),
            ("Battle for the Nexus", 5.0),
            ("Malogia", 5.0),
            ("Untaris", 5.0),
            ("Katalund", 5.0),
            ("Forax", 5.0),
            ("Belladonna's Garden", 5.5),
            ("Parasite Chambers", 5.5),
            ("Puppet Master's Encore", 5.5),
            ("Cnidarian Reef", 5.5),
            ("Deadwater Docks", 5.5),
            ("Woodland Labyrinth", 5.5),
            ("The Crawling Depths", 5.5),
            ("Ice Tomb", 6.0),
            ("Mad God Mayhem", 6.0),
            ("Sulfurous Wetlands", 6.0),
            ("Mountain Temple", 6.0),
            ("Lair of Draconis", 6.0),
            ("Tomb of the Ancients", 6.0),
            ("The Third Dimension", 6.0),
            ("Lair of Shaitan", 6.0),
            ("Wine Cellar", 6.0),
            ("Secluded Thicket", 6.5),
            ("High Tech Terror", 6.5),
            ("Ice Citadel", 7.0),
            ("The Nest", 7.0),
            ("Cultist Hideout", 7.0),
            ("Fungal Cavern", 7.5),
            ("Crystal Cavern", 7.5),
            ("Spectral Penitentiary", 8.0),
            ("Lost Halls", 8.0),
            ("Kogbold Steamworks", 8.0),
            ("The Void", 8.5),
            ("Oryx's Sanctuary", 9.5),
            ("The Shatters", 10.0),
        ],
    },
];

/// A name to compare by: lower case, no apostrophes or quotes, single spaces.
pub fn plain(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}' | '"'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// How often a character completed a dungeon (its counts from the character list, with the clears the app saw). One
/// the game does not count (the Neo alien dungeons): the clears the app saw, None without any (not known).
pub fn completed(counts: Option<&BTreeMap<String, i32>>, dungeon: &str) -> Option<i32> {
    // the name as it is first (nearly always there), matched loosely only when not: this runs for every dungeon of
    // every bonus each frame
    let p = plain(dungeon);
    let found = counts.and_then(|c| c.get(dungeon).copied().or_else(|| c.iter().find(|(n, _)| plain(n) == p).map(|(_, v)| *v)));
    if !counted_names().contains(&p) {
        return found.filter(|n| *n > 0);
    }
    Some(found.unwrap_or(0))
}

/// The dungeons the game counts, by their plain names (worked out once).
fn counted_names() -> &'static std::collections::HashSet<String> {
    static NAMES: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| lg_gamedata::char_stats::dungeon_names().map(plain).collect())
}

/// A character's dungeon counts: those its character list sent (at the last login), and where that list has a dungeon
/// not done yet, the times the app saw the character clear it since (a run ending in victory, the one going on too). A
/// dungeon done so counts at once, not only after the next login. None: neither is known.
pub fn counts(app: &crate::App, c: &crate::characters::Char) -> Option<BTreeMap<String, i32>> {
    let dv = &app.dungeon_visits;
    let cleared = dv
        .visits
        .iter()
        .chain(dv.current.iter())
        .filter(|v| v.victory && v.character(&app.characters) == Some(c.char_id))
        .map(|v| v.dungeon.as_str());
    with_cleared(c.dungeons.as_ref(), cleared)
}

/// The counts with the dungeons cleared added where they have none.
pub fn with_cleared<'a>(counts: Option<&BTreeMap<String, i32>>, cleared: impl Iterator<Item = &'a str>) -> Option<BTreeMap<String, i32>> {
    let mut seen: BTreeMap<String, (String, i32)> = BTreeMap::new(); // by plain name: the name, how often
    for d in cleared {
        seen.entry(plain(d)).or_insert_with(|| (d.to_string(), 0)).1 += 1;
    }
    if counts.is_none() && seen.is_empty() {
        return None;
    }
    let mut out = counts.cloned().unwrap_or_default();
    for (p, (name, n)) in seen {
        match out.iter_mut().find(|(k, _)| plain(k) == p) {
            Some((_, v)) if *v > 0 => {}
            Some((_, v)) => *v = n,
            None => {
                out.insert(name, n);
            }
        }
    }
    Some(out)
}

/// A set's progress for a character: done, of the dungeons the game counts, and those it does not count.
pub fn progress(set: &Set, counts: Option<&BTreeMap<String, i32>>) -> (usize, usize, usize) {
    let mut out = (0, 0, 0);
    for (d, _) in set.dungeons {
        match completed(counts, d) {
            Some(n) => {
                out.1 += 1;
                if n > 0 {
                    out.0 += 1;
                }
            }
            None => out.2 += 1,
        }
    }
    out
}

/// The dungeons of a set still to do (those the game does not count too: they may be).
pub fn left(set: &Set, counts: Option<&BTreeMap<String, i32>>) -> Vec<String> {
    set.dungeons.iter().filter(|(d, _)| completed(counts, d).is_none_or(|n| n == 0)).map(|(d, _)| d.to_string()).collect()
}

/// The bonuses tracked, by name.
pub fn tracked(value: &str) -> Vec<String> {
    value.split('|').map(str::trim).filter(|n| SETS.iter().any(|s| s.name == *n)).map(str::to_string).collect()
}

/// The value with a bonus tracked, or no longer.
pub fn toggled(value: &str, name: &str) -> String {
    let mut all = tracked(value);
    match all.iter().position(|n| n == name) {
        Some(i) => {
            all.remove(i);
        }
        None => all.push(name.to_string()),
    }
    all.join("|")
}

/// The key a bonus has on the quest route ("bonus:<name>").
pub fn route_key(name: &str) -> String {
    format!("bonus:{name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dungeon_cleared_counts_before_the_next_login() {
        let list: BTreeMap<String, i32> = [("Pirate Cave".to_string(), 2)].into_iter().collect();
        let c = with_cleared(Some(&list), ["Spider Den", "Spider Den", "Pirate Cave", "Oryxs Castle"].into_iter()).unwrap();
        // the list's own count stays; what it has not yet is counted from the runs (names matched loosely)
        assert_eq!(c.get("Pirate Cave"), Some(&2));
        assert_eq!(c.get("Spider Den"), Some(&2));
        assert_eq!(completed(Some(&c), "Oryx's Castle"), Some(1));
        assert_eq!(
            left(&SETS[0], Some(&c)).iter().filter(|d| ["Pirate Cave", "Spider Den", "Oryx's Castle"].contains(&d.as_str())).count(),
            0
        );
        // nothing known at all: still nothing
        assert_eq!(with_cleared(None, std::iter::empty()), None);
    }

    #[test]
    fn counts_a_set_for_a_character() {
        let tunnel = SETS.iter().find(|s| s.name == "Tunnel Rat").unwrap();
        let counts: BTreeMap<String, i32> = [("Pirate Cave".to_string(), 3), ("Oryx's Castle".to_string(), 1)].into_iter().collect();
        assert_eq!(progress(tunnel, Some(&counts)), (2, 12, 0));
        assert_eq!(left(tunnel, Some(&counts)).len(), 10);
        // the names as the game writes them
        assert_eq!(completed(Some(&counts), "Oryx\u{2019}s Castle"), Some(1));
        assert_eq!(completed(None, "Santa's Workshop"), Some(0));
        // the game does not count the Neo dungeons: a clear the app saw counts, else not known
        assert_eq!(completed(None, "Neo Katalund"), None);
        let seen = with_cleared(Some(&counts), ["Neo Katalund"].into_iter()).unwrap();
        assert_eq!(completed(Some(&seen), "Neo Katalund"), Some(1));
        assert_eq!(completed(Some(&seen), "Neo Untaris"), None);
        // the Neo alien dungeons are not counted
        let farther = SETS.iter().find(|s| s.name == "Farther Out").unwrap();
        assert_eq!(progress(farther, None), (0, 0, 4));
    }

    #[test]
    fn every_dungeon_has_a_difficulty_and_known_set() {
        assert_eq!(SETS.len(), 13);
        assert!(SETS.iter().all(|s| !s.dungeons.is_empty()));
    }

    #[test]
    fn toggles() {
        assert_eq!(toggled("", "First Steps"), "First Steps");
        assert_eq!(toggled("First Steps|Far Out", "First Steps"), "Far Out");
        assert_eq!(tracked("Nope|Far Out"), vec!["Far Out".to_string()]);
    }
}
