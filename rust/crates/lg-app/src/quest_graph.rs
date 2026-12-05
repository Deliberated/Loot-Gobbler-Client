//! The quest route as a graph of dungeon bundles: what each mission on the way to your goals still asks (all of
//! these dungeons, one of several, any so many of a difficulty, anything else), each opening the bundles of the
//! mission after it, the last ones bringing a goal's rewards. Bundles open at the same time share runs: a dungeon's
//! runs flow into the difficulties they fit and count for the fame bonuses whose sets have it. The cheapest of two
//! paths into a mission is taken (see [`crate::quest_route`]).

use crate::fame_bonus::{plain, route_key};
use crate::missions::{Missions, Status, View};
use crate::quest_route::{done, key, name, range, waits};
use std::collections::{BTreeMap, HashMap};

/// Where a dungeon counts besides its mission: the bonuses and the difficulties (their indices).
type Counts = (Vec<usize>, Vec<usize>);

/// What a bundle asks.
#[derive(Debug, Clone, PartialEq)]
pub enum Bundle {
    /// All of these (one mission's): each dungeon and its runs left.
    All(Vec<(String, i32)>),
    /// One of these: the objective ("season:mission#objective", the picks' setting key), each option with its runs
    /// left and asked, the ones picked, the one taken: the picked one furthest along, else the one begun furthest;
    /// none while nothing is picked or begun (then none is assumed).
    OneOf { id: String, options: Vec<(String, i32, i32)>, picked: Vec<String>, front: Option<String> },
    /// Any so many dungeons of a difficulty: lowest, highest, how many are left (`needed`) of how many the mission asks
    /// (its progress: asked - needed), how many of those left the runs beside it give (or one split off ahead of it),
    /// the dungeon to show in front (one giving runs, else the one you run most).
    Range { low: f64, high: f64, needed: i32, asked: i32, fed: i32, front: Option<String> },
    /// Anything else asked (kills, realms, experience), or a mission done and waiting to be claimed.
    Other(String),
    /// A fame bonus's dungeons still to do that the route does not run anyway.
    Bonus(Vec<String>),
}

/// A bundle, the mission it is of ("season:mission", or "bonus:<name>"), its name, its column: the step it opens in,
/// and before (0) or after (1) a run split off ahead of it in that step.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub bundle: Bundle,
    pub mission: String,
    pub name: String,
    pub level: usize,
    pub sub: usize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    /// Solid: a bundle done (its mission) opens the other, or leads into it (a run split off).
    pub opens: Vec<(usize, usize)>,
    /// Solid: a bundle bringing a goal (its key).
    pub to_goal: Vec<(usize, String)>,
    /// Dashed: runs of a bundle counting for a difficulty bundle, how many.
    pub flows: Vec<(usize, usize, i32)>,
    /// Solid: a block a fame bonus needs too (its key).
    pub counts_for: Vec<(usize, String)>,
    /// Dashed: a later block whose runs can count for a fame bonus (its key), the dungeon also in the bonus's own
    /// block to do now instead: either way.
    pub or_later: Vec<(usize, String)>,
    /// A fame bonus block's dungeons that a later block runs as well (block, dungeon): counted once, there.
    pub either: Vec<(usize, String)>,
    /// Dotted: a bundle with a dungeon a difficulty could take its runs from (any that fits, run while the difficulty
    /// is open), where no runs are planned to come from it.
    pub could: Vec<(usize, usize)>,
    /// The goals, in order: key, name.
    pub goals: Vec<(String, String)>,
    /// Each mission and the one it waits for; the names; the missions claimed already.
    pub after: BTreeMap<String, String>,
    pub names: BTreeMap<String, String>,
    pub finished: Vec<String>,
}

impl Graph {
    /// The runs the route asks in all.
    pub fn runs(&self) -> i32 {
        self.nodes
            .iter()
            .map(|n| match &n.bundle {
                Bundle::All(v) => v.iter().map(|(_, r)| *r).sum(),
                // the one taken, else (none yet) the fewest any of them leaves
                Bundle::OneOf { options, front, .. } => match front {
                    Some(f) => options.iter().find(|o| &o.0 == f).map_or(0, |o| o.1),
                    None => options.iter().map(|o| o.1).min().unwrap_or(0),
                },
                Bundle::Range { needed, fed, .. } => (needed - fed).max(0),
                Bundle::Bonus(v) => v.len() as i32,
                Bundle::Other(_) => 0,
            })
            .sum::<i32>()
            - self.either.len() as i32
    }
}

/// The graph to the goals; `difficulty`: each dungeon's rating; `pool`: the dungeons to take for "any of a
/// difficulty" (the one you run most first); `picks`: the dungeons picked where one of several will do; `bonuses`:
/// the fame bonuses tracked, each its name and the dungeons of its set still to do.
pub fn graph(
    missions: &Missions,
    goal_keys: &[String],
    difficulty: &HashMap<String, f64>,
    pool: &[String],
    picks: &HashMap<String, Vec<String>>,
    bonuses: &[(String, Vec<String>)],
    now_s: i64,
) -> Graph {
    let views = missions.views(now_s);
    let by: HashMap<String, &View> = views.iter().flat_map(|(_, l)| l.iter()).map(|v| (key(v), v)).collect();
    let (tracked, before) = waits(missions, goal_keys, now_s);
    let level_of = |k: &str| {
        let (mut l, mut at) = (0, k.to_string());
        while let Some(p) = before.get(&at) {
            l += 1;
            at = p.clone();
            if l > 64 {
                break;
            }
        }
        l
    };
    let fits = |d: &str, lo: f64, hi: f64| difficulty.get(d).is_some_and(|r| *r >= lo - 1e-9 && *r <= hi + 1e-9);
    let pool_rank = |d: &str| pool.iter().position(|p| p == d).unwrap_or(usize::MAX);
    let mut g =
        Graph { after: tracked.iter().filter_map(|k| before.get(k).map(|p| (k.clone(), p.clone()))).collect(), ..Default::default() };
    let mut order: Vec<&String> = tracked.iter().collect();
    order.sort_by_key(|k| (level_of(k), (*k).clone()));
    let mut of_mission: HashMap<String, Vec<usize>> = HashMap::new();
    for k in order {
        let Some(v) = by.get(k) else { continue };
        let level = level_of(k);
        let mname = name(v);
        g.names.insert(k.clone(), mname.clone());
        // a goal claimed already (or waiting to open again) is none any more: nothing leads to it, nothing to get
        let claimed = done(v) && v.status != Status::Claimable;
        if goal_keys.contains(k) && !claimed {
            g.goals.push((k.clone(), mname.clone()));
        }
        let mut bundles: Vec<Bundle> = Vec::new();
        if done(v) {
            if v.status == Status::Claimable {
                bundles.push(Bundle::Other(format!("{mname}: done, claim it")));
            } else {
                g.finished.push(k.clone());
            }
        } else if !v.mission.complete(&v.progress).unwrap_or(false) {
            // (a mission done waiting for the one before it has none: that one's bundles open what it opens)
            let m = v.mission;
            let mut all: Vec<(String, i32)> = Vec::new();
            let mut rest: Vec<Bundle> = Vec::new();
            for gi in m.groups() {
                let left = |i: usize| m.conds[i].as_ref().map_or(0, |c| c.amount - v.progress.get(i).copied().unwrap_or(0));
                if gi.iter().any(|&i| left(i) <= 0) {
                    continue; // met
                }
                let conds: Vec<(usize, &crate::missions::Cond)> = gi.iter().filter_map(|&i| m.conds[i].as_ref().map(|c| (i, c))).collect();
                let dungeon = |c: &crate::missions::Cond| matches!(c.kind, 3 | 14);
                if conds.len() == 1 {
                    let (i, c) = conds[0];
                    match c.kind {
                        3 | 14 => all.push((c.target_text(), left(i))),
                        4 | 12 => {
                            let (low, high) = range(&c.target_text());
                            rest.push(Bundle::Range { low, high, needed: left(i), asked: c.amount, fed: 0, front: None });
                        }
                        _ => {
                            let t = c.text();
                            rest.push(Bundle::Other(if left(i) < c.amount { format!("{t} ({} to go)", left(i)) } else { t }));
                        }
                    }
                } else if !conds.is_empty() && conds.iter().all(|(_, c)| dungeon(c)) {
                    let id = format!("{k}#{}", gi.first().copied().unwrap_or(0));
                    let options: Vec<(String, i32, i32)> = conds.iter().map(|(i, c)| (c.target_text(), left(*i), c.amount)).collect();
                    let picked: Vec<String> = picks
                        .get(&id)
                        .map(|p| p.iter().filter(|n| options.iter().any(|o| &o.0 == *n)).cloned().collect())
                        .unwrap_or_default();
                    // the one taken: picked, else begun (the furthest along); none while neither
                    let front = options
                        .iter()
                        .filter(|o| if picked.is_empty() { o.1 < o.2 } else { picked.contains(&o.0) })
                        .min_by_key(|o| (o.1, pool_rank(&o.0)))
                        .map(|o| o.0.clone());
                    rest.push(Bundle::OneOf { id, options, picked, front });
                } else if !conds.is_empty() {
                    rest.push(Bundle::Other(conds.iter().map(|(_, c)| c.text()).collect::<Vec<_>>().join(" or ")));
                }
            }
            if !all.is_empty() {
                bundles.push(Bundle::All(all));
            }
            bundles.extend(rest);
        }
        let ids: Vec<usize> = bundles
            .into_iter()
            .map(|b| {
                g.nodes.push(Node { bundle: b, mission: k.clone(), name: mname.clone(), level, sub: 0 });
                g.nodes.len() - 1
            })
            .collect();
        of_mission.insert(k.clone(), ids);
    }
    // a mission's dungeons where one of them counts elsewhere too (a difficulty beside it, a fame bonus): split by
    // where they count (the ones counting for the same, together), so the lines leave from the ones that count
    let bonus_dungeons: Vec<String> = bonuses.iter().flat_map(|(_, l)| l.iter().map(|d| plain(d))).collect();
    let range_at: Vec<(usize, f64, f64)> = g
        .nodes
        .iter()
        .filter_map(|n| match n.bundle {
            Bundle::Range { low, high, .. } => Some((n.level, low, high)),
            _ => None,
        })
        .collect();
    let shared =
        |d: &str, level: usize| bonus_dungeons.contains(&plain(d)) || range_at.iter().any(|(l, lo, hi)| *l == level && fits(d, *lo, *hi));
    let old = std::mem::take(&mut g.nodes);
    let mut remap: Vec<Vec<usize>> = Vec::new();
    for n in old {
        match &n.bundle {
            Bundle::All(v) if v.len() > 1 && v.iter().any(|(d, _)| shared(d, n.level)) => {
                // where a dungeon counts: the bonuses whose sets have it, the difficulties beside it it fits
                let counts = |d: &str| -> (Vec<usize>, Vec<usize>) {
                    let b = (0..bonuses.len()).filter(|&i| bonuses[i].1.iter().any(|x| plain(x) == plain(d))).collect();
                    let r = (0..range_at.len()).filter(|&i| range_at[i].0 == n.level && fits(d, range_at[i].1, range_at[i].2)).collect();
                    (b, r)
                };
                let mut groups: Vec<(Counts, Vec<(String, i32)>)> = Vec::new();
                for x in v {
                    let k = counts(&x.0);
                    match groups.iter_mut().find(|g| g.0 == k) {
                        Some(g) => g.1.push(x.clone()),
                        None => groups.push((k, vec![x.clone()])),
                    }
                }
                let mut ids = Vec::new();
                for (_, part) in groups {
                    g.nodes.push(Node { bundle: Bundle::All(part), ..n.clone() });
                    ids.push(g.nodes.len() - 1);
                }
                remap.push(ids);
            }
            _ => {
                g.nodes.push(n);
                remap.push(vec![g.nodes.len() - 1]);
            }
        }
    }
    for ids in of_mission.values_mut() {
        *ids = ids.iter().flat_map(|i| remap[*i].clone()).collect();
    }
    // the difficulties: the runs of the bundles beside them (the same step) that fit, the narrowest first
    let mut ranges: Vec<usize> = (0..g.nodes.len()).filter(|&i| matches!(g.nodes[i].bundle, Bundle::Range { .. })).collect();
    ranges.sort_by(|a, b| {
        let w = |i: usize| match g.nodes[i].bundle {
            Bundle::Range { low, high, .. } => high - low,
            _ => 0.0,
        };
        w(*a).total_cmp(&w(*b))
    });
    for &r in &ranges {
        let Bundle::Range { low, high, needed, .. } = g.nodes[r].bundle else { continue };
        let level = g.nodes[r].level;
        let mut fed = 0;
        let mut front = None;
        for s in 0..g.nodes.len() {
            if s == r || g.nodes[s].level != level || fed >= needed {
                continue;
            }
            let give = match &g.nodes[s].bundle {
                Bundle::All(v) => v.iter().filter(|(d, _)| fits(d, low, high)).map(|(d, n)| (d.clone(), *n)).collect::<Vec<_>>(),
                Bundle::OneOf { options, front: Some(front), .. } => {
                    options.iter().filter(|o| &o.0 == front && fits(front, low, high)).map(|o| (o.0.clone(), o.1)).collect()
                }
                // a narrower difficulty's runs fit the wider one
                Bundle::Range { low: l2, high: h2, needed: n2, front: f2, .. }
                    if *l2 >= low - 1e-9 && *h2 <= high + 1e-9 && (h2 - l2) < high - low =>
                {
                    vec![(f2.clone().unwrap_or_default(), *n2)]
                }
                _ => Vec::new(),
            };
            let n: i32 = give.iter().map(|x| x.1).sum::<i32>().min(needed - fed);
            if n > 0 {
                fed += n;
                g.flows.push((s, r, n));
                if front.is_none() {
                    front = give.first().map(|x| x.0.clone()).filter(|d| !d.is_empty());
                }
            }
        }
        let front = front.or_else(|| pool.iter().find(|d| fits(d, low, high)).cloned());
        if let Bundle::Range { fed: f, front: fr, .. } = &mut g.nodes[r].bundle {
            *f = fed;
            *fr = front;
        }
    }
    // the bundles a mission's open: those of the mission it waits for (through any done waiting for theirs)
    let resolve = |k: &str| -> Vec<usize> {
        let mut at = before.get(k);
        let mut depth = 0;
        while let Some(p) = at {
            depth += 1;
            if depth > 64 {
                break;
            }
            match of_mission.get(p) {
                Some(ids) if !ids.is_empty() => return ids.clone(),
                _ => at = before.get(p),
            }
        }
        Vec::new()
    };
    for i in 0..g.nodes.len() {
        for s in resolve(&g.nodes[i].mission) {
            g.opens.push((s, i));
        }
    }
    for (gk, _) in &g.goals {
        let own = of_mission.get(gk).cloned().unwrap_or_default();
        let from = if own.is_empty() { resolve(gk) } else { own };
        g.to_goal.extend(from.into_iter().map(|i| (i, gk.clone())));
    }
    // the fame bonuses: a dungeon the route runs counts there; the one a difficulty takes gets a run split off ahead
    // of it; the rest are run from the start. One the route runs only later is in the bonus's own block too: it can
    // be done now for the bonus alone, or later with the mission (dashed)
    // the blocks of dungeons several bonuses need: which bonuses, the block
    let mut shared_blocks: Vec<(Vec<&str>, usize)> = Vec::new();
    for (bname, left) in bonuses {
        let bkey = route_key(bname);
        g.goals.push((bkey.clone(), bname.clone()));
        g.names.insert(bkey.clone(), bname.clone());
        let mut rest = Vec::new();
        let mut instead = Vec::new();
        for d in left {
            let p = plain(d);
            // one of several none is taken of yet: linked, the dungeon still counted with the bonus's own
            for i in 0..g.nodes.len() {
                if let Bundle::OneOf { options, front: None, .. } = &g.nodes[i].bundle
                    && options.iter().any(|o| plain(&o.0) == p)
                    && !g.counts_for.contains(&(i, bkey.clone()))
                {
                    g.counts_for.push((i, bkey.clone()));
                }
            }
            let runs_it = g.nodes.iter().position(|n| match &n.bundle {
                Bundle::All(v) => v.iter().any(|(x, _)| plain(x) == p),
                Bundle::OneOf { front: Some(f), .. } => plain(f) == p,
                _ => false,
            });
            if let Some(i) = runs_it {
                if g.nodes[i].level > 0 {
                    if !g.or_later.contains(&(i, bkey.clone())) {
                        g.or_later.push((i, bkey.clone()));
                    }
                    instead.push(d.clone());
                } else if !g.counts_for.contains(&(i, bkey.clone())) {
                    g.counts_for.push((i, bkey.clone()));
                }
                continue;
            }
            let taken = (0..g.nodes.len()).find(|&i| match &g.nodes[i].bundle {
                Bundle::Range { needed, fed, front: Some(f), .. } => plain(f) == p && fed < needed,
                _ => false,
            });
            if let Some(r) = taken {
                let (mission, name, level) = (g.nodes[r].mission.clone(), g.nodes[r].name.clone(), g.nodes[r].level);
                g.nodes.push(Node { bundle: Bundle::All(vec![(d.clone(), 1)]), mission, name, level, sub: 0 });
                let s = g.nodes.len() - 1;
                g.nodes[r].sub = 1;
                if let Bundle::Range { fed, .. } = &mut g.nodes[r].bundle {
                    *fed += 1;
                }
                // what opened the difficulty opens the run split off, which leads into it
                for e in g.opens.iter_mut().filter(|e| e.1 == r) {
                    e.1 = s;
                }
                g.opens.push((s, r));
                g.flows.push((s, r, 1));
                if level > 0 {
                    g.or_later.push((s, bkey.clone()));
                    instead.push(d.clone());
                } else {
                    g.counts_for.push((s, bkey.clone()));
                }
                continue;
            }
            // other tracked bonuses need it too: a block of its own, run once for all of them, together with the
            // others the same bonuses need (the next bonus finds it run by the route, above)
            let needs: Vec<&str> = bonuses.iter().filter(|(_, l)| l.iter().any(|x| plain(x) == p)).map(|(n, _)| n.as_str()).collect();
            if needs.len() > 1 {
                match shared_blocks.iter().find(|(n, _)| *n == needs).map(|(_, i)| *i) {
                    Some(i) => {
                        if let Bundle::All(v) = &mut g.nodes[i].bundle {
                            v.push((d.clone(), 1));
                        }
                    }
                    None => {
                        g.nodes.push(Node {
                            bundle: Bundle::All(vec![(d.clone(), 1)]),
                            mission: bkey.clone(),
                            name: bname.clone(),
                            level: 0,
                            sub: 0,
                        });
                        g.to_goal.push((g.nodes.len() - 1, bkey.clone()));
                        shared_blocks.push((needs, g.nodes.len() - 1));
                    }
                }
                continue;
            }
            rest.push(d.clone());
        }
        if left.is_empty() {
            g.finished.push(bkey.clone());
        } else if !rest.is_empty() || !instead.is_empty() {
            let at = g.nodes.len();
            g.either.extend(instead.iter().map(|d| (at, d.clone())));
            rest.extend(instead);
            g.nodes.push(Node { bundle: Bundle::Bonus(rest), mission: bkey.clone(), name: bname.clone(), level: 0, sub: 0 });
            g.to_goal.push((at, bkey));
        }
    }
    // a difficulty can take its runs from any dungeon that fits: the bundles holding one that can be run while it is
    // open (its step or later; a fame bonus's any time)
    for r in 0..g.nodes.len() {
        let Bundle::Range { low, high, .. } = g.nodes[r].bundle else { continue };
        for s in 0..g.nodes.len() {
            if s == r || g.flows.iter().any(|f| f.0 == s && f.1 == r) || g.opens.contains(&(s, r)) {
                continue;
            }
            let n = &g.nodes[s];
            let has = match &n.bundle {
                Bundle::All(v) => n.level >= g.nodes[r].level && v.iter().any(|(d, _)| fits(d, low, high)),
                Bundle::OneOf { options, .. } => n.level >= g.nodes[r].level && options.iter().any(|o| fits(&o.0, low, high)),
                Bundle::Bonus(v) => v.iter().any(|d| fits(d, low, high)),
                _ => false,
            };
            if has {
                g.could.push((s, r));
            }
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::missions::{Cond, Mission, Season};
    use lg_world::json::Json;

    fn cond(kind: i32, target: &str, amount: i32) -> Option<Cond> {
        Some(Cond { kind, target: Some(Json::String(target.into())), amount, time: None })
    }

    fn mission(id: i32, name: &str, parents: &str, conds: Vec<Option<Cond>>, spread: Option<&str>) -> Option<Mission> {
        Some(Mission {
            id,
            name: Some(name.into()),
            parents_str: Some(parents.into()),
            conds,
            cond_spread: spread.map(str::to_string),
            ..Default::default()
        })
    }

    /// Nightmares (Abyss, Puppet) opens Echoes (one of three) and Blizzard (4 of 5.5-10); Blizzard opens Frostbound
    /// (5 of 7-10).
    fn frostbound() -> Missions {
        let season = Season {
            id: 59,
            name: Some("S".into()),
            current: 1,
            available: 1,
            end_date: 0,
            missions: vec![
                mission(5, "Nightmares", "", vec![cond(3, "Abyss of Demons", 1), cond(3, "Puppet Master's Theatre", 1)], None),
                mission(
                    6,
                    "Echoes",
                    "5",
                    vec![cond(3, "Cnidarian Reef", 3), cond(3, "The Crawling Depths", 3), cond(3, "Parasite Chambers", 3)],
                    Some("111"),
                ),
                mission(7, "Blizzard", "5", vec![cond(12, "5.5-10", 4)], None),
                mission(9, "Frostbound", "7", vec![cond(12, "7-10", 5)], None),
            ],
            game_data: None,
        };
        let mut m = Missions { defs: Some(vec![season]), ..Default::default() };
        m.fetched = 1;
        m
    }

    fn difficulty() -> HashMap<String, f64> {
        [
            ("Cnidarian Reef", 5.5),
            ("The Crawling Depths", 5.5),
            ("Parasite Chambers", 5.5),
            ("Spectral Penitentiary", 8.0),
            ("Abyss of Demons", 4.0),
        ]
        .into_iter()
        .map(|(n, d)| (n.to_string(), d))
        .collect()
    }

    #[test]
    fn a_claimed_goal_is_no_goal() {
        // Echoes claimed while still tracked: no reward box for it (nothing would lead into it), Frostbound stays
        let mut m = frostbound();
        m.progs.insert("59:6".into(), crate::missions::Prog { progress: vec![3, 0, 0], state: 2, ..Default::default() });
        let goals = vec!["59:6".to_string(), "59:9".to_string()];
        let g = graph(&m, &goals, &difficulty(), &[], &HashMap::new(), &[], 0);
        let keys: Vec<&str> = g.goals.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["59:9"]);
        assert!(g.finished.contains(&"59:6".to_string()));
    }

    #[test]
    fn bundles_open_one_another() {
        let goals = vec!["59:6".to_string(), "59:9".to_string()];
        let pool = vec!["Spectral Penitentiary".to_string()];
        let g = graph(&frostbound(), &goals, &difficulty(), &pool, &HashMap::new(), &[], 0);
        let at = |m: &str| (0..g.nodes.len()).find(|&i| g.nodes[i].mission == m).unwrap();
        let (night, echoes, blizzard, frost) = (at("59:5"), at("59:6"), at("59:7"), at("59:9"));
        assert_eq!(g.nodes[night].bundle, Bundle::All(vec![("Abyss of Demons".into(), 1), ("Puppet Master's Theatre".into(), 1)]));
        // Nightmares opens both; Blizzard opens Frostbound; the last ones bring the goals
        assert!(g.opens.contains(&(night, echoes)) && g.opens.contains(&(night, blizzard)) && g.opens.contains(&(blizzard, frost)));
        assert!(g.to_goal.contains(&(echoes, "59:6".into())) && g.to_goal.contains(&(frost, "59:9".into())));
        // nothing picked or begun for Echoes: none taken, no runs flow into Blizzard (they could: dotted)
        assert!(matches!(&g.nodes[echoes].bundle, Bundle::OneOf { front: None, .. }));
        assert!(g.flows.is_empty() && g.could.contains(&(echoes, blizzard)));
        assert_eq!(g.runs(), 2 + 3 + 4 + 5);
        // picked: the Cnidarian Reef's runs give 3 of Blizzard's 4
        let picks: HashMap<String, Vec<String>> = [("59:6#0".to_string(), vec!["Cnidarian Reef".to_string()])].into_iter().collect();
        let g = graph(&frostbound(), &goals, &difficulty(), &pool, &picks, &[], 0);
        assert!(g.flows.contains(&(echoes, blizzard, 3)));
        assert!(matches!(&g.nodes[blizzard].bundle, Bundle::Range { fed: 3, .. }));
        assert_eq!(g.runs(), 2 + 3 + 1 + 5);
    }

    #[test]
    fn a_dungeon_counting_elsewhere_too_gets_a_block_of_its_own() {
        let goals = vec!["59:6".to_string()];
        let bonus = vec![("Tunnel Rat".to_string(), vec!["Abyss of Demons".to_string()])];
        let g = graph(&frostbound(), &goals, &difficulty(), &[], &HashMap::new(), &bonus, 0);
        let block = |d: &str| (0..g.nodes.len()).find(|&i| g.nodes[i].bundle == Bundle::All(vec![(d.into(), 1)])).unwrap();
        let (abyss, theatre) = (block("Abyss of Demons"), block("Puppet Master's Theatre"));
        let echoes = (0..g.nodes.len()).find(|&i| g.nodes[i].mission == "59:6").unwrap();
        // both open Echoes; only the Abyss counts for Tunnel Rat
        assert!(g.opens.contains(&(abyss, echoes)) && g.opens.contains(&(theatre, echoes)));
        assert_eq!(g.counts_for, vec![(abyss, "bonus:Tunnel Rat".to_string())]);
    }

    #[test]
    fn a_pick_changes_the_flow_and_a_bonus_splits_a_run_off() {
        let goals = vec!["59:6".to_string(), "59:9".to_string()];
        let pool = vec!["Spectral Penitentiary".to_string()];
        let picks: HashMap<String, Vec<String>> = [("59:6#0".to_string(), vec!["The Crawling Depths".to_string()])].into_iter().collect();
        let bonus = vec![("Travel of the Decade".to_string(), vec!["Spectral Penitentiary".to_string(), "The Hive".to_string()])];
        let g = graph(&frostbound(), &goals, &difficulty(), &pool, &picks, &bonus, 0);
        let echoes = (0..g.nodes.len()).find(|&i| g.nodes[i].mission == "59:6").unwrap();
        assert!(matches!(&g.nodes[echoes].bundle, Bundle::OneOf { front: Some(f), .. } if f == "The Crawling Depths"));
        // one Spectral Penitentiary run split off ahead of the 7-10 ones, counting for the bonus
        let split = (0..g.nodes.len()).find(|&i| g.nodes[i].bundle == Bundle::All(vec![("Spectral Penitentiary".into(), 1)])).unwrap();
        let frost = (0..g.nodes.len()).find(|&i| g.nodes[i].mission == "59:9" && i != split).unwrap();
        assert!(g.opens.contains(&(split, frost)) && g.or_later.contains(&(split, "bonus:Travel of the Decade".into())));
        assert!(matches!(&g.nodes[frost].bundle, Bundle::Range { fed: 1, .. }));
        // the rest of the set from the start, the Spectral Penitentiary too (now, or later with Frostbound: counted
        // once)
        let own = (0..g.nodes.len()).find(|&i| g.nodes[i].bundle == Bundle::Bonus(vec!["The Hive".into(), "Spectral Penitentiary".into()]));
        let own = own.expect("the bonus's own block");
        assert_eq!(g.either, vec![(own, "Spectral Penitentiary".to_string())]);
        let without = graph(&frostbound(), &goals, &difficulty(), &pool, &picks, &[], 0);
        assert_eq!(g.runs(), without.runs() + 1, "the Hive's run added, the Spectral's counted once");
    }

    #[test]
    fn a_missions_dungeons_counting_for_the_same_bonus_stay_together() {
        // Nightmares' two dungeons both in the bonus: one block, leading to the mission and counting for the bonus
        let goals = vec!["59:5".to_string()];
        let bonus = vec![("Both".to_string(), vec!["Abyss of Demons".to_string(), "Puppet Master's Theatre".to_string()])];
        let g = graph(&frostbound(), &goals, &difficulty(), &[], &HashMap::new(), &bonus, 0);
        let night: Vec<usize> = (0..g.nodes.len()).filter(|&i| g.nodes[i].mission == "59:5").collect();
        assert_eq!(night.len(), 1, "{:?}", g.nodes);
        assert!(g.counts_for.contains(&(night[0], "bonus:Both".into())));
        assert!(g.to_goal.contains(&(night[0], "59:5".into())));
    }

    #[test]
    fn a_dungeon_two_bonuses_need_is_run_once_for_both() {
        let bonuses = vec![
            ("Tunnel Rat".to_string(), vec!["Forbidden Jungle".to_string(), "Snake Pit".to_string(), "Spider Den".to_string()]),
            ("Jungle Fever".to_string(), vec!["Forbidden Jungle".to_string(), "Pirate Cave".to_string(), "Spider Den".to_string()]),
        ];
        let g = graph(&frostbound(), &[], &difficulty(), &[], &HashMap::new(), &bonuses, 0);
        // the two both need: one block
        let both = Bundle::All(vec![("Forbidden Jungle".into(), 1), ("Spider Den".into(), 1)]);
        let jungle = (0..g.nodes.len()).find(|&i| g.nodes[i].bundle == both);
        let jungle = jungle.expect("Forbidden Jungle and Spider Den in a block of their own");
        assert!(g.to_goal.contains(&(jungle, "bonus:Tunnel Rat".into())));
        assert!(g.counts_for.contains(&(jungle, "bonus:Jungle Fever".into())));
        // in neither bonus's own block
        assert!(g.nodes.iter().any(|n| n.bundle == Bundle::Bonus(vec!["Snake Pit".into()])));
        assert!(g.nodes.iter().any(|n| n.bundle == Bundle::Bonus(vec!["Pirate Cave".into()])));
        assert_eq!(g.runs(), 4, "the jungle and the den counted once");
    }

    #[test]
    fn a_bonus_dungeon_a_later_mission_runs_can_be_done_now_too() {
        // Echoes (a step in) picks the Cnidarian Reef, which the bonus needs: in the bonus's block now, dashed from Echoes
        let goals = vec!["59:6".to_string()];
        let picks: HashMap<String, Vec<String>> = [("59:6#0".to_string(), vec!["Cnidarian Reef".to_string()])].into_iter().collect();
        let bonus = vec![("Reef".to_string(), vec!["Cnidarian Reef".to_string()])];
        let g = graph(&frostbound(), &goals, &difficulty(), &[], &picks, &bonus, 0);
        let echoes = (0..g.nodes.len()).find(|&i| g.nodes[i].mission == "59:6").unwrap();
        let own = (0..g.nodes.len()).find(|&i| g.nodes[i].bundle == Bundle::Bonus(vec!["Cnidarian Reef".into()])).unwrap();
        assert_eq!(g.nodes[own].level, 0);
        assert!(g.or_later.contains(&(echoes, "bonus:Reef".into())) && !g.counts_for.contains(&(echoes, "bonus:Reef".into())));
        assert!(g.to_goal.contains(&(own, "bonus:Reef".into())));
        let without = graph(&frostbound(), &goals, &difficulty(), &[], &picks, &[], 0);
        assert_eq!(g.runs(), without.runs());
    }
}
