//! The loot road: for each character, the dungeons it ran in its own order, what dropped in each run, what it
//! equipped afterwards, and why it stopped running each dungeon (the last new loot, just once, nothing new, or still
//! at it). The Playbag's "Farming loot" viewpoint draws it.

use crate::characters::Characters;
use crate::collection::{self, Collection};
use crate::dungeon_visits::{DungeonVisits, Visit};
use crate::localtime::Zone;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Dungeons entered from inside another: the branch forks off its parent's when the character ran that too.
pub const SUB_DUNGEONS: [(&str, &str); 6] = [
    ("The Void", "Lost Halls"),
    ("Cultist Hideout", "Lost Halls"),
    ("Crystal Cavern", "Fungal Cavern"),
    ("Oryx's Chamber", "Oryx's Castle"),
    ("Wine Cellar", "Oryx's Chamber"),
    ("Oryx's Sanctuary", "Wine Cellar"),
];
/// A drop still counts for a visit this long after leaving it (a bag picked up on the way out), as in Battles.
const AFTER_MS: i64 = 60_000;
/// An item equipped this long before its drop was recorded still counts as equipped afterwards.
const EQUIP_SLACK_MS: i64 = 60_000;
/// A dungeon among a living character's last this many runs is still being farmed.
const GOING_RUNS: usize = 3;

/// One drop on a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drop {
    /// The character's run it came in (0: its first run).
    pub run: usize,
    pub item: i32,
    /// When it was recorded (ms).
    pub at: i64,
    /// The character equipped it afterwards (or wears it now).
    pub worn: bool,
    /// The first of its kind for this character from this dungeon.
    pub new: bool,
}

/// How a branch ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Run once.
    Once,
    /// Among the character's last runs, and it lives: still farming.
    Going,
    /// Stopped; the last new loot it brought (equipped ones first), and how many runs of it followed.
    Got { item: i32, after: usize },
    /// Stopped without new loot.
    Nothing,
}

/// One dungeon of a character's road.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub dungeon: String,
    /// The branch it forks off (an index into the road's branches), None: off the character's line.
    pub parent: Option<usize>,
    /// How deep in the tree: 0 off the character's line, 1 a sub-dungeon's...
    pub depth: usize,
    /// The character's runs that were this dungeon, in order.
    pub runs: Vec<usize>,
    /// The start of each of them (ms).
    pub starts: Vec<i64>,
    pub drops: Vec<Drop>,
    pub end: End,
}

/// One character's road.
#[derive(Debug, Clone, PartialEq)]
pub struct Road {
    pub char_id: i32,
    /// How many runs the character made.
    pub runs: usize,
    /// When the first and the last started (ms).
    pub first: i64,
    pub last: i64,
    /// In tree order: each branch followed by the ones forking off it; the roots by their first run.
    pub branches: Vec<Branch>,
    /// The dungeons run once without loot, left off the branches: the run and the dungeon.
    pub singles: Vec<(usize, String)>,
}

impl Road {
    /// How many drops are on it.
    pub fn drops(&self) -> usize {
        self.branches.iter().map(|b| b.drops.len()).sum()
    }
}

#[derive(Debug, Default)]
pub struct LootRoads {
    /// The characters with any run, the one played last first.
    pub roads: Vec<Road>,
    /// What they were worked out from: a change works them out again.
    seen: Option<[i64; 7]>,
}

/// The character's equips from the holdings journal: when, and the item's name.
fn equips(journal: &[String], zone: &Zone) -> HashMap<i32, Vec<(i64, String)>> {
    let mut out: HashMap<i32, Vec<(i64, String)>> = HashMap::new();
    for line in journal {
        // "<local time>  char:<id> <padding> Equipped <slot>: <old> -> <new>"
        let Some((time, rest)) = line.split_once("  ") else { continue };
        let Some(rest) = rest.trim_start().strip_prefix("char:") else { continue };
        let Some((id, rest)) = rest.split_once(' ') else { continue };
        let Some(change) = rest.trim_start().strip_prefix("Equipped ") else { continue };
        let (Ok(id), Some((_, new)), Some(at)) = (id.parse::<i32>(), change.split_once(" -> "), zone.parse_local(time)) else {
            continue;
        };
        // the enchantments follow the name in brackets
        let name = new.split_once(" [").map_or(new, |(n, _)| n).trim();
        if name != "empty" {
            out.entry(id).or_default().push((at, name.to_string()));
        }
    }
    out
}

impl LootRoads {
    /// Works the roads out again if anything they come from changed; true if it did.
    pub fn refresh(
        &mut self,
        visits: &DungeonVisits,
        chars: &Characters,
        collection: &Collection,
        journal: &[String],
        zone: &Zone,
        data: &lg_gamedata::GameData,
    ) -> bool {
        let drops: i64 = collection.all().map(|(_, e)| e.history.as_ref().map_or(0, |h| h.len() as i64)).sum();
        let seen = [
            visits.visits.len() as i64,
            visits.visits.first().map_or(0, |v| v.start),
            visits.visits.iter().filter(|v| v.hidden).count() as i64,
            visits.current.as_ref().map_or(0, |v| v.start),
            drops,
            journal.len() as i64,
            chars.all().map(|c| c.samples.len() as i64 + i64::from(c.alive)).sum(),
        ];
        if self.seen == Some(seen) {
            return false;
        }
        self.seen = Some(seen);
        self.roads = roads(visits, chars, collection, journal, zone, data);
        true
    }

    pub fn road(&self, char_id: i32) -> Option<&Road> {
        self.roads.iter().find(|r| r.char_id == char_id)
    }
}

/// Every character's road, the one played last first.
pub fn roads(
    visits: &DungeonVisits,
    chars: &Characters,
    collection: &Collection,
    journal: &[String],
    zone: &Zone,
    data: &lg_gamedata::GameData,
) -> Vec<Road> {
    // each character's visits, oldest first (the one in progress last)
    let mut by_char: BTreeMap<i32, Vec<(&Visit, bool)>> = BTreeMap::new();
    for v in visits.visits.iter().rev().filter(|v| !v.hidden) {
        if let Some(c) = v.character(chars) {
            by_char.entry(c).or_default().push((v, false));
        }
    }
    if let Some(v) = &visits.current
        && let Some(c) = v.character(chars)
    {
        by_char.entry(c).or_default().push((v, true));
    }
    // the drops, by dungeon, oldest first
    let mut drops: HashMap<&str, Vec<(i64, i32)>> = HashMap::new();
    for (id, e) in collection.all() {
        for f in e.history.iter().flatten().filter(|f| f.source == collection::DROP && f.at > 0) {
            drops.entry(f.r#where.as_str()).or_default().push((f.at, id));
        }
    }
    for d in drops.values_mut() {
        d.sort_unstable();
    }
    let equips = equips(journal, zone);
    let name = |id: i32| data.items.item(id).map(|i| i.name.as_str());
    let mut out: Vec<Road> = Vec::new();
    for (char_id, list) in by_char {
        let ch = chars.get(char_id);
        let alive = ch.is_some_and(|c| c.alive);
        let worn_now: HashSet<i32> = ch.and_then(|c| c.equipment.clone()).unwrap_or_default().into_iter().collect();
        let mine = equips.get(&char_id);
        let worn = |item: i32, at: i64| {
            worn_now.contains(&item)
                || name(item).is_some_and(|n| mine.is_some_and(|m| m.iter().any(|(t, e)| *t >= at - EQUIP_SLACK_MS && e == n)))
        };
        let n = list.len();
        // the dungeons in the order first run
        let mut order: Vec<&str> = Vec::new();
        let mut runs: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, (v, _)) in list.iter().enumerate() {
            let r = runs.entry(v.dungeon.as_str()).or_default();
            if r.is_empty() {
                order.push(v.dungeon.as_str());
            }
            r.push(i);
        }
        let mut flat: Vec<Branch> = Vec::new();
        let mut singles = Vec::new();
        for d in order {
            let rs = &runs[d];
            let mut got: HashSet<i32> = HashSet::new();
            let mut ds: Vec<Drop> = Vec::new();
            for &i in rs {
                let (v, current) = list[i];
                let end = if current { i64::MAX } else { v.start + v.duration_ms.max(0) + AFTER_MS };
                for &(at, item) in drops.get(d).into_iter().flatten().filter(|(at, _)| *at >= v.start && *at <= end) {
                    ds.push(Drop { run: i, item, at, worn: worn(item, at), new: got.insert(item) });
                }
            }
            let last = *rs.last().expect("a run");
            let end = if rs.len() == 1 {
                End::Once
            } else if alive && last + GOING_RUNS >= n {
                End::Going
            } else {
                let new = ds.iter().filter(|x| x.new);
                match new.clone().rfind(|x| x.worn).or_else(|| new.clone().next_back()) {
                    Some(x) => End::Got { item: x.item, after: rs.iter().filter(|&&r| r > x.run).count() },
                    None => End::Nothing,
                }
            };
            let starts = rs.iter().map(|&i| list[i].0.start).collect();
            flat.push(Branch { dungeon: d.to_string(), parent: None, depth: 0, runs: rs.clone(), starts, drops: ds, end });
        }
        // run once without loot: a dot on the character's line, unless a kept sub-dungeon forks off it
        let mut keep: HashSet<String> =
            flat.iter().filter(|b| b.runs.len() > 1 || !b.drops.is_empty()).map(|b| b.dungeon.clone()).collect();
        loop {
            let more: Vec<String> = keep
                .iter()
                .filter_map(|d| SUB_DUNGEONS.iter().find(|(s, _)| s == d).map(|(_, p)| p.to_string()))
                .filter(|p| !keep.contains(p) && flat.iter().any(|b| &b.dungeon == p))
                .collect();
            if more.is_empty() {
                break;
            }
            keep.extend(more);
        }
        let (flat, gone): (Vec<Branch>, Vec<Branch>) = flat.into_iter().partition(|b| keep.contains(&b.dungeon));
        singles.extend(gone.into_iter().map(|b| (b.runs[0], b.dungeon)));
        singles.sort();
        out.push(Road {
            char_id,
            runs: n,
            first: list.first().map_or(0, |(v, _)| v.start),
            last: list.last().map_or(0, |(v, _)| v.start),
            branches: tree(flat),
            singles,
        });
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.last));
    out
}

/// The branches in tree order: the roots by their first run, each followed by its sub-dungeons (depth first).
fn tree(flat: Vec<Branch>) -> Vec<Branch> {
    let parent_of = |d: &str| SUB_DUNGEONS.iter().find(|(s, _)| *s == d).map(|(_, p)| *p);
    let names: HashSet<String> = flat.iter().map(|b| b.dungeon.clone()).collect();
    let mut kids: HashMap<String, Vec<Branch>> = HashMap::new();
    let mut roots = Vec::new();
    for b in flat {
        match parent_of(&b.dungeon).filter(|p| names.contains(*p)) {
            Some(p) => kids.entry(p.to_string()).or_default().push(b),
            None => roots.push(b),
        }
    }
    fn walk(mut b: Branch, depth: usize, parent: Option<usize>, kids: &mut HashMap<String, Vec<Branch>>, out: &mut Vec<Branch>) {
        b.depth = depth;
        b.parent = parent;
        let me = out.len();
        let mine = kids.remove(&b.dungeon).unwrap_or_default();
        out.push(b);
        for k in mine {
            walk(k, depth + 1, Some(me), kids, out);
        }
    }
    let mut out = Vec::new();
    for b in roots {
        walk(b, 0, None, &mut kids, &mut out);
    }
    // a sub-dungeon whose parent sits under it (cannot happen with the list above): kept as a root
    for (_, bs) in kids {
        for b in bs {
            walk(b, 0, None, &mut HashMap::new(), &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characters::{Char, Sample};
    use crate::collection::Find;
    use crate::dungeon_visits::Look;

    const MIN: i64 = 60_000;

    fn visit(d: &str, start: i64) -> Visit {
        let mut v = Visit::new(d, start);
        v.duration_ms = 5 * MIN;
        v.look = Some(Look { class_type: 784, ..Default::default() });
        v
    }

    fn setup(runs: &[(&str, i64)]) -> (DungeonVisits, Characters) {
        let mut visits = DungeonVisits::default();
        // kept newest first
        for (d, t) in runs.iter().rev() {
            visits.visits.push(visit(d, *t));
        }
        let mut chars = Characters::default();
        let mut c = Char { char_id: 7, class_type: 784, class_name: "Priest".into(), ..Default::default() };
        c.samples = (0..200).map(|i| Sample { t: i * 5 * MIN, fame: 0 }).collect();
        chars.order.push(7);
        chars.chars.insert(7, c);
        (visits, chars)
    }

    fn drop(col: &mut Collection, item: i32, d: &str, at: i64) {
        col.record(item, Find::of(collection::DROP, 0, d, "", at, "t"));
    }

    fn data() -> lg_gamedata::GameData {
        let mut g = lg_gamedata::GameData::default();
        for (id, n) in [(1, "Coral Bow"), (2, "Coral Silk Armor"), (3, "Bow of the Void")] {
            g.items.insert(lg_gamedata::items::Item { name: n.into(), ..lg_gamedata::items::Item::new(id) });
        }
        g
    }

    #[test]
    fn farmed_until_loot_then_more_runs() {
        let runs: Vec<(&str, i64)> = (0..6)
            .map(|i| ("Ocean Trench", (i * 10 + 1) * MIN))
            .chain([("Lost Halls", 100 * MIN)])
            .chain([("The Void", 106 * MIN), ("Pirate Cave", 120 * MIN), ("Snake Pit", 130 * MIN), ("Spider Den", 140 * MIN)])
            .collect();
        let (visits, mut chars) = setup(&runs);
        chars.chars.get_mut(&7).expect("char").alive = false;
        let mut col = Collection::default();
        drop(&mut col, 1, "Ocean Trench", 12 * MIN);
        drop(&mut col, 2, "Ocean Trench", 33 * MIN);
        drop(&mut col, 3, "The Void", 108 * MIN);
        let journal = vec!["1970-01-01T01:00:00  char:7          Equipped 2: empty -> Coral Silk Armor [12]".to_string()];
        let zone = Zone::default();
        let r = &roads(&visits, &chars, &col, &journal, &zone, &data())[0];
        assert_eq!(r.runs, 11);
        let names: Vec<(&str, usize)> = r.branches.iter().map(|b| (b.dungeon.as_str(), b.depth)).collect();
        assert_eq!(names, [("Ocean Trench", 0), ("Lost Halls", 0), ("The Void", 1)]);
        let ot = &r.branches[0];
        assert_eq!(ot.drops.len(), 2);
        // armor equipped (the journal's time is before the drop: not counted), bow not
        assert!(!ot.drops[0].worn);
        assert_eq!(ot.end, End::Got { item: 2, after: 2 });
        assert_eq!(r.branches[1].end, End::Once);
        assert_eq!(r.branches[2].parent, Some(1));
        assert_eq!(r.singles.iter().map(|(_, d)| d.as_str()).collect::<Vec<_>>(), ["Pirate Cave", "Snake Pit", "Spider Den"]);
    }

    #[test]
    fn worn_loot_wins_and_going_while_alive() {
        let runs: Vec<(&str, i64)> = (0..4).map(|i| ("Ocean Trench", (i * 10 + 1) * MIN)).collect();
        let (visits, chars) = setup(&runs);
        let mut col = Collection::default();
        drop(&mut col, 2, "Ocean Trench", 2 * MIN);
        drop(&mut col, 1, "Ocean Trench", 22 * MIN);
        let journal = vec!["1970-01-01T00:05:00  char:7          Equipped 2: empty -> Coral Silk Armor [12]".to_string()];
        let zone = Zone::default();
        // alive and these are its last runs: still farming
        let r = &roads(&visits, &chars, &col, &journal, &zone, &data())[0];
        assert_eq!(r.branches[0].end, End::Going);
        assert!(r.branches[0].drops[0].worn);
        // dead: the worn armor is what it got, though the bow came later
        let mut chars = chars;
        chars.chars.get_mut(&7).expect("char").alive = false;
        let r = &roads(&visits, &chars, &col, &journal, &zone, &data())[0];
        assert_eq!(r.branches[0].end, End::Got { item: 2, after: 3 });
    }
}
