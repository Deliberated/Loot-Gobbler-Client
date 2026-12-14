//! The loot road: for each character, the dungeons it ran in its own order, what dropped in each run, which of it
//! was kept (equipped, put in the vault, or forged into something: then also what the forge made), and why it
//! stopped running each dungeon (the last new loot, kept loot first; just once; nothing new; or still at it). The
//! Playbag's "Farming loot" viewpoint draws it.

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
    /// The character that ran for it.
    pub by: i32,
    /// Who equipped it afterwards: the character itself (or it wears it now), else another of yours.
    pub worn: Option<i32>,
    /// Where in the vault it went afterwards (or is now).
    pub vault: Option<Stored>,
    /// In this character's inventory now (not equipped, not in the vault).
    pub held: Option<i32>,
    /// It went into the forge: what that made (-1: something crafted, which not known; 0: nothing, as when
    /// dismantled for essence).
    pub forged: Option<i32>,
    /// The first of its kind for this character from this dungeon.
    pub new: bool,
}

impl Drop {
    /// Worth keeping: equipped, put in the vault, or forged into something.
    pub fn kept(&self) -> bool {
        self.worn.is_some() || self.vault.is_some() || self.held.is_some() || self.forged.is_some_and(|m| m != 0)
    }
}

/// Where a copy of an item is held now.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Holder {
    Vault(Stored),
    Char(i32),
}

/// Every copy held now, by item: in the vaults' chests or a character's inventory, with when that was seen.
fn holders(places: &HashMap<String, crate::holdings::Place>) -> HashMap<i32, Vec<(i64, Holder)>> {
    let mut out: HashMap<i32, Vec<(i64, Holder)>> = HashMap::new();
    for (key, place) in places {
        let who = if key == crate::holdings::VAULT || key == crate::holdings::SEASONAL_VAULT {
            None
        } else if let Some(id) = key.strip_prefix("char:").and_then(|s| s.parse::<i32>().ok()) {
            Some(id)
        } else {
            continue;
        };
        for (section, slots) in &place.sections {
            if who.is_some() && section != crate::holdings::SLOTS {
                continue;
            }
            for s in slots.iter().filter(|s| !s.empty()) {
                let h = match who {
                    Some(id) => Holder::Char(id),
                    None => Holder::Vault(Stored { chest: section.clone(), seasonal: key == crate::holdings::SEASONAL_VAULT }),
                };
                out.entry(s.item).or_default().push((place.seen_at, h));
            }
        }
    }
    out
}

/// A place in the vault: its chest (as the holdings name it, `holdings::VAULT_CHEST` when only a vault visit told)
/// and whether it was the seasonal vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub chest: String,
    pub seasonal: bool,
}

/// One use of the forge on a road: what it made from the road's drops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Craft {
    pub at: i64,
    /// The character's run it came after (its last run started before it).
    pub run: usize,
    /// What it made (-1: one of `options`).
    pub made: i32,
    pub options: Vec<i32>,
    /// Who forged it (another character may have used the drops).
    pub char_id: i32,
    /// The drops that went in: branch and drop (indices into the road's branches and their drops).
    pub from: Vec<(usize, usize)>,
    /// What else went in, not dropped on this road.
    pub others: Vec<i32>,
}

/// How a branch ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Run once.
    Once,
    /// Among the character's last runs, and it lives: still farming.
    Going,
    /// Stopped; the last new loot it brought (kept ones first), and how many runs of it followed.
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
    /// The dungeons none of whose loot was kept, left off the branches (dots on the line): each as a root branch.
    pub others: Vec<Branch>,
    /// What the forge made from its drops, oldest first.
    pub crafts: Vec<Craft>,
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
    seen: Option<[i64; 9]>,
    /// The last road of several characters together asked for, by what it was asked for (gone when the roads are
    /// worked out again).
    merged: std::sync::Mutex<Option<(String, std::sync::Arc<Road>)>>,
}

/// What went into the vault, from the holdings journal: item name -> when, and where. A vault visit's "+n Item" (new copies
/// there since the visit before), and a move from you into a vault chest.
fn vaulted(journal: &[String], zone: &Zone) -> HashMap<String, Vec<(i64, Stored)>> {
    let mut out: HashMap<String, Vec<(i64, Stored)>> = HashMap::new();
    for line in journal {
        let Some((time, rest)) = line.split_once("  ") else { continue };
        let rest = rest.trim_start();
        if !rest.starts_with("vault") {
            continue;
        }
        let Some(at) = zone.parse_local(time) else { continue };
        let (tag, text) = rest.split_once(' ').map_or((rest, ""), |(a, t)| (a, t.trim_start()));
        let seasonal = tag.contains("seasonal");
        let at_chest = |chest: &str| Stored { chest: chest.to_string(), seasonal };
        if let Some(m) = text.strip_prefix("move: ") {
            // "A, slot n (item a) <-> B, slot m (item b)": a goes to B, b to A
            let Some((a, b)) = m.split_once(" <-> ") else { continue };
            let side = |s: &str| -> Option<(String, String)> {
                let (who, r) = s.split_once(", slot ")?;
                let item = r.split_once(" (")?.1.strip_suffix(')')?;
                Some((who.trim().to_string(), item.to_string()))
            };
            let (Some((wa, ia)), Some((wb, ib))) = (side(a), side(b)) else { continue };
            let into_vault = |from: &str, to: &str| from == "you" && to != "you" && !to.starts_with("Gift");
            for (item, go, to) in [(ia, into_vault(&wa, &wb), &wb), (ib, into_vault(&wb, &wa), &wa)] {
                if go && item != "empty" {
                    out.entry(item).or_default().push((at, at_chest(to)));
                }
            }
        } else if text.starts_with("vault visit") {
            // "...: 405 copies (+30 / -4)  +1 A, +2 B, -1 C"
            let Some((_, list)) = text.split_once(")  ") else { continue };
            for part in list.split(", ") {
                let Some(p) = part.trim().strip_prefix('+') else { continue };
                if let Some((_, name)) = p.split_once(' ') {
                    out.entry(name.to_string()).or_default().push((at, at_chest(crate::holdings::VAULT_CHEST)));
                }
            }
        }
    }
    out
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
    #[allow(clippy::too_many_arguments)]
    pub fn refresh(
        &mut self,
        visits: &DungeonVisits,
        chars: &Characters,
        collection: &Collection,
        places: &HashMap<String, crate::holdings::Place>,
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
            collection.forges.len() as i64,
            places.values().map(|p| p.seen_at).sum::<i64>(),
        ];
        if self.seen == Some(seen) {
            return false;
        }
        self.seen = Some(seen);
        *self.merged.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.roads = roads(visits, chars, collection, places, journal, zone, data);
        true
    }

    pub fn road(&self, char_id: i32) -> Option<&Road> {
        self.roads.iter().find(|r| r.char_id == char_id)
    }

    /// The road of several characters together (see [`merged`]), kept while `key` (what tells `keep`) stays the same.
    pub fn merged_cached(&self, key: &str, make: impl FnOnce() -> Road) -> std::sync::Arc<Road> {
        let mut m = self.merged.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((k, r)) = m.as_ref()
            && k == key
        {
            return r.clone();
        }
        let r = std::sync::Arc::new(make());
        *m = Some((key.to_string(), r.clone()));
        r
    }
}

/// Two forge uses this close are one (the log's and the collection's times of the same one).
const SAME_FORGE_MS: i64 = 5_000;

/// Every use of the forge known, oldest first: the logged ones, and before the log the items the collection saw
/// forged at one moment, what they made told by the recipes (0: none fits, as when dismantled).
pub fn forgings(collection: &Collection, data: &lg_gamedata::GameData) -> Vec<collection::Forging> {
    let mut out: Vec<collection::Forging> = collection.forges.clone();
    let mut gone: BTreeMap<i64, collection::Forging> = BTreeMap::new();
    for (id, e) in collection.all() {
        for f in e.history.iter().flatten().filter(|f| f.source == collection::FORGED && f.at > 0) {
            let g = gone.entry(f.at).or_insert_with(|| collection::Forging {
                at: f.at,
                char_id: f.seen.as_ref().map_or(0, |s| s.char_id),
                guessed: true,
                ..Default::default()
            });
            g.used.push(id);
        }
    }
    let labels = |i: i32| data.items.item(i).map(|it| it.labels.iter().cloned().collect()).unwrap_or_default();
    // what the collection does not watch (set tokens, essences...) went in unseen
    let unseen = |i: i32| !data.items.item(i).is_some_and(|it| it.is_collectible());
    for (at, mut g) in gone {
        if out.iter().any(|f| (f.at - at).abs() <= SAME_FORGE_MS) {
            continue;
        }
        g.used.sort_unstable();
        // the recipes it fits with nothing missing, else those it fits with only unwatched items missing; several: one
        // of them; none: dismantled
        let fits = |unseen: &dyn Fn(i32) -> bool| -> Vec<i32> {
            data.recipes.iter().filter(|(_, r)| r.made_from(&g.used, labels, unseen)).map(|(id, _)| *id).collect()
        };
        let exact = fits(&|_| false);
        let loose = if exact.is_empty() { fits(&unseen) } else { exact };
        let mut loose = loose;
        loose.sort_unstable();
        g.made = loose;
        out.push(g);
    }
    out.sort_by_key(|f| f.at);
    out
}

/// What a forge use made: its item, -1 one of several, 0 nothing.
fn made(f: &collection::Forging) -> i32 {
    match f.made[..] {
        [] => 0,
        [m] => m,
        [m, ..] if !f.guessed => m,
        _ => -1,
    }
}

/// What every road is worked out from: the drops by dungeon, the equips, the vault, the forge uses and which drop
/// went into which.
struct Sources<'a> {
    chars: &'a Characters,
    data: &'a lg_gamedata::GameData,
    /// The drops, by dungeon, oldest first.
    drops: HashMap<&'a str, Vec<(i64, i32)>>,
    equips: HashMap<i32, Vec<(i64, String)>>,
    vaulted: HashMap<String, Vec<(i64, Stored)>>,
    forges: Vec<collection::Forging>,
    /// (item, drop time) -> the forge use it went into.
    forged: HashMap<(i32, i64), usize>,
    /// (item, drop time) -> where it is held now: the copies held given to the latest drops of them (not forged).
    held: HashMap<(i32, i64), Holder>,
}

impl<'a> Sources<'a> {
    fn new(
        chars: &'a Characters,
        collection: &'a Collection,
        places: &HashMap<String, crate::holdings::Place>,
        journal: &[String],
        zone: &Zone,
        data: &'a lg_gamedata::GameData,
    ) -> Self {
        let mut drops: HashMap<&str, Vec<(i64, i32)>> = HashMap::new();
        for (id, e) in collection.all() {
            for f in e.history.iter().flatten().filter(|f| f.source == collection::DROP && f.at > 0) {
                drops.entry(f.r#where.as_str()).or_default().push((f.at, id));
            }
        }
        for d in drops.values_mut() {
            d.sort_unstable();
        }
        // each forge use takes, of every item put in, the latest drop of it before (not taken yet)
        let forges = forgings(collection, data);
        let mut all_drops: HashMap<i32, Vec<i64>> = HashMap::new();
        for d in drops.values().flatten() {
            all_drops.entry(d.1).or_default().push(d.0);
        }
        let mut forged: HashMap<(i32, i64), usize> = HashMap::new();
        for (k, f) in forges.iter().enumerate() {
            for &item in &f.used {
                let before = all_drops.get(&item).into_iter().flatten().filter(|&&at| at < f.at && !forged.contains_key(&(item, at))).max();
                if let Some(&at) = before {
                    forged.insert((item, at), k);
                }
            }
        }
        // the copies held now: each the latest drop of it before it was seen (not forged, not given one yet)
        let mut held: HashMap<(i32, i64), Holder> = HashMap::new();
        for (item, copies) in holders(places) {
            let Some(ats) = all_drops.get(&item) else { continue };
            for (seen, h) in copies {
                let latest =
                    ats.iter().filter(|&&at| at <= seen && !forged.contains_key(&(item, at)) && !held.contains_key(&(item, at))).max();
                if let Some(&at) = latest {
                    held.insert((item, at), h);
                }
            }
        }
        Sources { chars, data, drops, equips: equips(journal, zone), vaulted: vaulted(journal, zone), forges, forged, held }
    }

    fn name(&self, id: i32) -> Option<&str> {
        self.data.items.item(id).map(|i| i.name.as_str())
    }

    /// Who equipped a drop: the character that ran for it first (or wears it now), else the first other one of
    /// yours after the drop.
    fn worn(&self, by: i32, item: i32, at: i64) -> Option<i32> {
        let n = self.name(item)?;
        let after = |m: &Vec<(i64, String)>| m.iter().filter(|(t, e)| *t >= at - EQUIP_SLACK_MS && e == n).map(|(t, _)| *t).min();
        let now = self.chars.get(by).and_then(|c| c.equipment.as_ref()).is_some_and(|e| e.contains(&item));
        if now || self.equips.get(&by).is_some_and(|m| after(m).is_some()) {
            return Some(by);
        }
        self.equips.iter().filter(|(id, _)| **id != by).filter_map(|(id, m)| after(m).map(|t| (t, *id))).min().map(|(_, id)| id)
    }

    /// The road of these runs (oldest first; each with whether it is the one in progress, and whose it is):
    /// `char_id` 0 for several characters' together.
    fn road(&self, char_id: i32, list: &[(&Visit, bool, i32)]) -> Road {
        let alive = list.iter().any(|(_, _, c)| self.chars.get(*c).is_some_and(|c| c.alive));
        let n = list.len();
        // the dungeons in the order first run
        let mut order: Vec<&str> = Vec::new();
        let mut runs: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, (v, _, _)) in list.iter().enumerate() {
            let r = runs.entry(v.dungeon.as_str()).or_default();
            if r.is_empty() {
                order.push(v.dungeon.as_str());
            }
            r.push(i);
        }
        let mut flat: Vec<Branch> = Vec::new();
        for d in order {
            let rs = &runs[d];
            let mut got: HashSet<i32> = HashSet::new();
            let mut ds: Vec<Drop> = Vec::new();
            for &i in rs {
                let (v, current, by) = list[i];
                let end = if current { i64::MAX } else { v.start + v.duration_ms.max(0) + AFTER_MS };
                for &(at, item) in self.drops.get(d).into_iter().flatten().filter(|(at, _)| *at >= v.start && *at <= end) {
                    let vault = self
                        .name(item)
                        .and_then(|n| self.vaulted.get(n))
                        .and_then(|v| v.iter().find(|(t, _)| *t > at))
                        .map(|(_, s)| s.clone());
                    let forged = self.forged.get(&(item, at)).map(|&k| made(&self.forges[k]));
                    let worn = self.worn(by, item, at);
                    // not seen going anywhere (as when moved on another PC): where a copy is now
                    let now = if worn.is_none() && vault.is_none() && forged.is_none() { self.held.get(&(item, at)) } else { None };
                    let (vault, held) = match now {
                        Some(Holder::Vault(s)) => (Some(s.clone()), None),
                        Some(Holder::Char(c)) => (vault, Some(*c)),
                        None => (vault, None),
                    };
                    ds.push(Drop { run: i, item, at, by, worn, vault, held, forged, new: got.insert(item) });
                }
            }
            let last = *rs.last().expect("a run");
            let end = if rs.len() == 1 {
                End::Once
            } else if alive && last + GOING_RUNS >= n {
                End::Going
            } else {
                let new = ds.iter().filter(|x| x.new);
                match new.clone().rfind(|x| x.kept()).or_else(|| new.clone().next_back()) {
                    Some(x) => End::Got { item: x.item, after: rs.iter().filter(|&&r| r > x.run).count() },
                    None => End::Nothing,
                }
            };
            let starts = rs.iter().map(|&i| list[i].0.start).collect();
            flat.push(Branch { dungeon: d.to_string(), parent: None, depth: 0, runs: rs.clone(), starts, drops: ds, end });
        }
        // a branch only where some of its loot was kept (and the dungeons such a sub-dungeon is entered from); the rest
        // are dots on the line
        let mut keep: HashSet<String> = flat.iter().filter(|b| b.drops.iter().any(Drop::kept)).map(|b| b.dungeon.clone()).collect();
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
        let (flat, others): (Vec<Branch>, Vec<Branch>) = flat.into_iter().partition(|b| keep.contains(&b.dungeon));
        let branches = tree(flat);
        // the forge uses its drops went into
        let mut crafts: Vec<Craft> = Vec::new();
        for (bi, b) in branches.iter().enumerate() {
            for (di, d) in b.drops.iter().enumerate() {
                let Some(&k) = self.forged.get(&(d.item, d.at)) else { continue };
                let f = &self.forges[k];
                match crafts.iter_mut().find(|c| c.at == f.at) {
                    Some(c) => c.from.push((bi, di)),
                    None => crafts.push(Craft {
                        at: f.at,
                        run: list.iter().rposition(|(v, _, _)| v.start <= f.at).unwrap_or(0),
                        made: made(f),
                        options: if made(f) == -1 { f.made.clone() } else { Vec::new() },
                        char_id: f.char_id,
                        from: vec![(bi, di)],
                        others: Vec::new(),
                    }),
                }
            }
        }
        for c in &mut crafts {
            let f = self.forges.iter().find(|f| f.at == c.at).expect("the use");
            let mut others = f.used.clone();
            for &(bi, di) in &c.from {
                if let Some(i) = others.iter().position(|&u| u == branches[bi].drops[di].item) {
                    others.remove(i);
                }
            }
            c.others = others;
        }
        // only what it surely made: not dismantled, not one of several recipes' results
        crafts.retain(|c| c.made > 0);
        crafts.sort_by_key(|c| c.at);
        Road {
            char_id,
            runs: n,
            first: list.first().map_or(0, |(v, _, _)| v.start),
            last: list.last().map_or(0, |(v, _, _)| v.start),
            branches,
            others,
            crafts,
        }
    }
}

/// Every run (oldest first, the one in progress last) with whose it is, of those `keep` lets through.
fn runs_of<'a>(visits: &'a DungeonVisits, chars: &Characters, keep: &dyn Fn(&Visit, i32) -> bool) -> Vec<(&'a Visit, bool, i32)> {
    let mut out: Vec<(&Visit, bool, i32)> = Vec::new();
    for v in visits.visits.iter().rev().filter(|v| !v.hidden) {
        if let Some(c) = v.character(chars).filter(|&c| keep(v, c)) {
            out.push((v, false, c));
        }
    }
    if let Some(v) = &visits.current
        && let Some(c) = v.character(chars).filter(|&c| keep(v, c))
    {
        out.push((v, true, c));
    }
    out
}

/// Every character's road, the one played last first.
pub fn roads(
    visits: &DungeonVisits,
    chars: &Characters,
    collection: &Collection,
    places: &HashMap<String, crate::holdings::Place>,
    journal: &[String],
    zone: &Zone,
    data: &lg_gamedata::GameData,
) -> Vec<Road> {
    let src = Sources::new(chars, collection, places, journal, zone, data);
    let mut by_char: BTreeMap<i32, Vec<(&Visit, bool, i32)>> = BTreeMap::new();
    for r in runs_of(visits, chars, &|_, _| true) {
        by_char.entry(r.2).or_default().push(r);
    }
    let mut out: Vec<Road> = by_char.into_iter().map(|(id, list)| src.road(id, &list)).collect();
    out.sort_by_key(|r| std::cmp::Reverse(r.last));
    out
}

/// One road of the runs of every character `keep` lets through, together in the order run (char id 0).
#[allow(clippy::too_many_arguments)]
pub fn merged(
    visits: &DungeonVisits,
    chars: &Characters,
    collection: &Collection,
    places: &HashMap<String, crate::holdings::Place>,
    journal: &[String],
    zone: &Zone,
    data: &lg_gamedata::GameData,
    keep: &dyn Fn(&Visit, i32) -> bool,
) -> Road {
    let src = Sources::new(chars, collection, places, journal, zone, data);
    let mut list = runs_of(visits, chars, keep);
    list.sort_by_key(|(v, current, _)| (*current, v.start));
    src.road(0, &list)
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
        let journal = vec![
            "1970-01-01T00:40:00  char:7          Equipped 2: empty -> Coral Silk Armor [12]".to_string(),
            "1970-01-01T01:50:00  char:7          Equipped 0: empty -> Bow of the Void []".to_string(),
        ];
        let zone = Zone::default();
        let r = &roads(&visits, &chars, &col, &HashMap::new(), &journal, &zone, &data())[0];
        assert_eq!(r.runs, 11);
        let names: Vec<(&str, usize)> = r.branches.iter().map(|b| (b.dungeon.as_str(), b.depth)).collect();
        assert_eq!(names, [("Ocean Trench", 0), ("Lost Halls", 0), ("The Void", 1)]);
        let ot = &r.branches[0];
        assert_eq!(ot.drops.len(), 2);
        // armor equipped, the coral bow not
        assert!(ot.drops[0].worn.is_none());
        assert_eq!(ot.drops[1].worn, Some(7));
        assert_eq!(ot.end, End::Got { item: 2, after: 2 });
        assert_eq!(r.branches[1].end, End::Once);
        assert_eq!(r.branches[2].parent, Some(1));
        assert_eq!(r.others.iter().map(|b| b.dungeon.as_str()).collect::<Vec<_>>(), ["Pirate Cave", "Snake Pit", "Spider Den"]);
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
        let r = &roads(&visits, &chars, &col, &HashMap::new(), &journal, &zone, &data())[0];
        assert_eq!(r.branches[0].end, End::Going);
        assert_eq!(r.branches[0].drops[0].worn, Some(r.char_id));
        // dead: the worn armor is what it got, though the bow came later
        let mut chars = chars;
        chars.chars.get_mut(&7).expect("char").alive = false;
        let r = &roads(&visits, &chars, &col, &HashMap::new(), &journal, &zone, &data())[0];
        assert_eq!(r.branches[0].end, End::Got { item: 2, after: 3 });
    }

    #[test]
    fn forged_together_both_kept_and_the_craft_shown() {
        let runs = [
            ("Spectral Penitentiary", MIN),
            ("Spectral Penitentiary", 10 * MIN),
            ("Haunted Cemetery", 20 * MIN),
            ("Haunted Cemetery", 30 * MIN),
            ("Pirate Cave", 40 * MIN),
            ("Snake Pit", 50 * MIN),
            ("Spider Den", 60 * MIN),
            ("Ocean Trench", 70 * MIN),
        ];
        let (visits, mut chars) = setup(&runs);
        chars.chars.get_mut(&7).expect("char").alive = false;
        let mut g = data();
        let mut vial = lg_gamedata::items::Item::new(10);
        vial.name = "Vial of Soul Extract".into();
        vial.labels.insert("ORG_SPECTRAL_CORE".into());
        g.items.insert(vial);
        g.items.insert(lg_gamedata::items::Item { name: "Amulet of Resurrection".into(), ..lg_gamedata::items::Item::new(11) });
        g.items.insert(lg_gamedata::items::Item { name: "Amulet of Dispersion".into(), ..lg_gamedata::items::Item::new(12) });
        g.recipes.insert(12, lg_gamedata::st_sets::Recipe { items: vec![(11, 1)], labels: vec![("ORG_SPECTRAL_CORE".into(), 1)] });
        let mut col = Collection::default();
        drop(&mut col, 10, "Spectral Penitentiary", 12 * MIN);
        drop(&mut col, 11, "Haunted Cemetery", 22 * MIN);
        drop(&mut col, 1, "Haunted Cemetery", 32 * MIN);
        // forged after the last run there, before the log: told by the recipe
        let mut gone = Find::of(collection::FORGED, 0, "Forge", "", 45 * MIN, "t");
        gone.seen = Some(crate::collection::Seen { char_id: 7, ..Default::default() });
        col.record(10, gone.clone());
        col.record(11, gone);
        let r = &roads(&visits, &chars, &col, &HashMap::new(), &[], &Zone::default(), &g)[0];
        let sp = r.branches.iter().find(|b| b.dungeon == "Spectral Penitentiary").expect("sp");
        let hc = r.branches.iter().find(|b| b.dungeon == "Haunted Cemetery").expect("hc");
        assert_eq!(sp.drops[0].forged, Some(12));
        assert_eq!(hc.drops[0].forged, Some(12));
        // the kept amulet ended the Cemetery, though a bow came later
        assert_eq!(hc.end, End::Got { item: 11, after: 1 });
        assert_eq!(r.crafts.len(), 1);
        let c = &r.crafts[0];
        assert_eq!((c.made, c.run, c.from.len()), (12, 4, 2));
        // the log, once kept, wins over the recipes
        let mut col2 = col;
        col2.forges.push(crate::collection::Forging { at: 45 * MIN + 100, char_id: 7, made: vec![99], used: vec![10, 11], guessed: false });
        let r = &roads(&visits, &chars, &col2, &HashMap::new(), &[], &Zone::default(), &g)[0];
        assert_eq!(r.crafts[0].made, 99);
    }

    #[test]
    fn merged_pools_characters_and_hides_nothing_kept() {
        let runs: Vec<(&str, i64)> = (0..4).map(|i| ("Ocean Trench", (i * 10 + 1) * MIN)).chain([("Pirate Cave", 50 * MIN)]).collect();
        let (mut visits, mut chars) = setup(&runs);
        // a second character's runs in between
        let mut c = Char { char_id: 8, class_type: 782, class_name: "Wizard".into(), ..Default::default() };
        c.samples = (0..200).map(|i| Sample { t: i * 5 * MIN + 1, fame: 0 }).collect();
        chars.order.push(8);
        chars.chars.insert(8, c);
        for t in [15, 25] {
            let mut v = visit("Ocean Trench", t * MIN);
            v.look = Some(Look { class_type: 782, ..Default::default() });
            visits.visits.insert(0, v);
        }
        visits.visits.sort_by_key(|v| std::cmp::Reverse(v.start));
        let mut col = Collection::default();
        drop(&mut col, 2, "Ocean Trench", 29 * MIN);
        drop(&mut col, 1, "Pirate Cave", 52 * MIN);
        let journal = vec!["1970-01-01T00:30:00  char:8          Equipped 2: empty -> Coral Silk Armor [12]".to_string()];
        let all = merged(&visits, &chars, &col, &HashMap::new(), &journal, &Zone::default(), &data(), &|_, _| true);
        assert_eq!((all.char_id, all.runs), (0, 7));
        let ot = &all.branches[0];
        assert_eq!((ot.dungeon.as_str(), ot.runs.len()), ("Ocean Trench", 6));
        assert_eq!((ot.drops[0].by, ot.drops[0].worn), (8, Some(8)));
        // the bow from the Pirate Cave was not kept: a dot, no branch
        assert_eq!(all.others.iter().map(|b| b.dungeon.as_str()).collect::<Vec<_>>(), ["Pirate Cave"]);
        // only the Priest's runs
        let one = merged(&visits, &chars, &col, &HashMap::new(), &journal, &Zone::default(), &data(), &|_, c| c == 7);
        assert_eq!(one.runs, 5);
        // the bow seen in the vault later, its way there not seen (moved on another PC): kept after all
        let mut places = HashMap::new();
        let vault = crate::holdings::Place {
            sections: vec![(crate::holdings::VAULT_CHEST.to_string(), vec![crate::holdings::Slot::new(1, None)])],
            seen_at: 60 * MIN,
            source: None,
        };
        places.insert(crate::holdings::VAULT.to_string(), vault);
        let all = merged(&visits, &chars, &col, &places, &journal, &Zone::default(), &data(), &|_, _| true);
        let pc = all.branches.iter().find(|b| b.dungeon == "Pirate Cave").expect("a branch now");
        assert_eq!(pc.drops[0].vault.as_ref().map(|s| s.chest.as_str()), Some(crate::holdings::VAULT_CHEST));
        // seen there before it dropped: another copy
        places.get_mut(crate::holdings::VAULT).unwrap().seen_at = 40 * MIN;
        let all = merged(&visits, &chars, &col, &places, &journal, &Zone::default(), &data(), &|_, _| true);
        assert!(all.branches.iter().all(|b| b.dungeon != "Pirate Cave"));
    }
}
