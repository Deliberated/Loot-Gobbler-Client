//! The way to the missions you track: each goal and every mission it needs first (recursively, its parents' parents
//! too), in steps as they open one after another. Where two paths lead into a mission (either one opens it), the
//! one with fewer runs left all the way back is taken. The missions of a step are open at the same time, so one run of a
//! dungeon counts for all of them: a step's dungeons are run as often as the mission needing the most runs asks.
//! Where an objective leaves a choice ("any one of"), the dungeon the step runs anyway is taken, else the one with the
//! fewest runs left; objectives asking for dungeons of a difficulty count the step's dungeons of that difficulty.

use crate::missions::{Missions, Status, View};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The setting holding the tracked missions, comma-separated: "season:mission@colour" (the colour each keeps while
/// tracked, a number).
pub const KEY: &str = "trackedMissions";

/// The tracked missions in a setting's value, with their colours (one without a colour: its place).
pub fn tracked(value: &str) -> Vec<(String, usize)> {
    value
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .enumerate()
        .map(|(i, e)| match e.split_once('@') {
            Some((k, c)) => (k.to_string(), c.parse().unwrap_or(i)),
            None => (e.to_string(), i),
        })
        .collect()
}

/// The tracked missions in a setting's value.
pub fn goals(value: &str) -> Vec<String> {
    tracked(value).into_iter().map(|(k, _)| k).collect()
}

/// The value with a mission tracked (in the first colour none of the others has), or no longer (the others keep
/// theirs).
pub fn toggled(value: &str, key: &str) -> String {
    let mut g = tracked(value);
    if let Some(i) = g.iter().position(|(k, _)| k == key) {
        g.remove(i);
    } else {
        let free = (0..).find(|c| !g.iter().any(|(_, x)| x == c)).unwrap_or(0);
        g.push((key.to_string(), free));
    }
    g.iter().map(|(k, c)| format!("{k}@{c}")).collect::<Vec<_>>().join(",")
}

/// The setting holding the dungeons picked to focus on where an objective lets one of several do:
/// "season:mission#objective=Dungeon|Dungeon;...".
pub const CHOICES_KEY: &str = "trackedChoices";

/// The picks in a setting's value, by objective.
pub fn choices(value: &str) -> HashMap<String, Vec<String>> {
    value
        .split(';')
        .filter_map(|e| e.split_once('='))
        .map(|(id, names)| (id.trim().to_string(), names.split('|').map(str::trim).filter(|n| !n.is_empty()).map(str::to_string).collect()))
        .filter(|(_, n): &(String, Vec<String>)| !n.is_empty())
        .collect()
}

/// The value with a dungeon picked for an objective, or no longer.
pub fn toggled_choice(value: &str, id: &str, dungeon: &str) -> String {
    let mut all: Vec<(String, Vec<String>)> = choices(value).into_iter().collect();
    all.sort();
    match all.iter_mut().find(|(k, _)| k == id) {
        Some((_, names)) => {
            if let Some(i) = names.iter().position(|n| n == dungeon) {
                names.remove(i);
            } else {
                names.push(dungeon.to_string());
            }
        }
        None => all.push((id.to_string(), vec![dungeon.to_string()])),
    }
    all.iter().filter(|(_, n)| !n.is_empty()).map(|(k, n)| format!("{k}={}", n.join("|"))).collect::<Vec<_>>().join(";")
}

/// An objective one of several dungeons will do: its options and what you picked of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    /// "season:mission#objective" (the setting's key).
    pub id: String,
    /// Each option: the dungeon, the runs left, the runs asked.
    pub options: Vec<(String, i32, i32)>,
    pub picked: Vec<String>,
    /// Those shown on the route (the picked ones first, the one with fewest runs left in front): the picked ones (else the one the route takes), and
    /// any other begun as far along as the least of them.
    pub shown: Vec<String>,
    /// Of those, the picked ones (else the one the route takes); the rest show greyed.
    pub base: Vec<String>,
}

/// A dungeon to run in a step.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteDungeon {
    pub name: String,
    pub runs: i32,
    /// The missions its runs count for, and their keys ("season:mission").
    pub missions: Vec<String>,
    pub keys: Vec<String>,
    /// The other dungeons an objective would take instead.
    pub instead_of: Vec<String>,
    /// Within this many seconds (an objective with a time limit).
    pub under: Option<i32>,
    /// The difficulties it is run for ("any dungeon of difficulty 6-10"), lowest and highest.
    pub fills: Vec<(f64, f64)>,
    /// Where it is one of several an objective lets do.
    pub choice: Option<Choice>,
    /// Shown beside another dungeon either of which will do (that one's runs are the ones counted).
    pub alt_of: Option<String>,
}

/// Dungeons of a difficulty a step needs: how many, and how many of its dungeons count already.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeTask {
    pub low: f64,
    pub high: f64,
    pub needed: i32,
    pub covered: i32,
    pub mission: String,
}

/// A fame bonus tracked: the dungeons of its set still to do that the route does not run anyway (those it runs count
/// for it there).
#[derive(Debug, Clone, PartialEq)]
pub struct BonusTask {
    /// "bonus:<name>".
    pub key: String,
    pub name: String,
    pub dungeons: Vec<String>,
}

/// One step: missions open at the same time, and what they ask.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Step {
    /// "season:mission", name, whether it is one of the goals.
    pub missions: Vec<(String, String, bool)>,
    pub dungeons: Vec<RouteDungeon>,
    /// Every objective asking for dungeons of a difficulty (those the planned runs cover too).
    pub ranges: Vec<RangeTask>,
    /// The rest it asks (kills, realms, experience), as sentences with what is left, and the mission's name.
    pub others: Vec<(String, String)>,
    /// Done and waiting to be claimed.
    pub to_claim: Vec<String>,
    /// Its objectives met already, waiting for the missions before it to open.
    pub ready: Vec<String>,
    /// Goals done already (claimed).
    pub finished: Vec<String>,
    /// Each mission's ("season:mission") the mission before it it waits for.
    pub after: BTreeMap<String, String>,
    /// The fame bonuses tracked (the first step only: their dungeons can be run any time).
    pub bonuses: Vec<BonusTask>,
}

impl Step {
    pub fn runs(&self) -> i32 {
        self.dungeons.iter().filter(|d| d.alt_of.is_none()).map(|d| d.runs).sum::<i32>()
            + self.ranges.iter().map(|r| (r.needed - r.covered).max(0)).sum::<i32>()
            + self.bonuses.iter().map(|b| b.dungeons.len() as i32).sum::<i32>()
    }
}

pub(crate) fn key(v: &View) -> String {
    format!("{}:{}", v.season.id, v.mission.id)
}

pub(crate) fn done(v: &View) -> bool {
    matches!(v.status, Status::Claimed | Status::Cooldown | Status::Claimable)
}

pub(crate) fn name(v: &View) -> String {
    v.mission.name.as_deref().unwrap_or("?").replace("(Repeatable)", "").trim().to_string()
}

/// The runs a mission's own objectives still ask (each objective open: its option with the fewest left).
fn own_left(v: &View) -> i32 {
    if done(v) {
        return 0;
    }
    let m = v.mission;
    m.groups()
        .iter()
        .map(|g| {
            let left = |i: &usize| m.conds[*i].as_ref().map_or(0, |c| (c.amount - v.progress.get(*i).copied().unwrap_or(0)).max(0));
            g.iter().map(left).min().unwrap_or(0)
        })
        .sum()
}

/// What a mission waits for: None once it is open (or done), else the mission before it on the cheaper path (either
/// of two paths opens it); and the runs left to it all the way back, its own included.
fn wait<'a>(
    k: &str,
    by: &HashMap<String, &'a View<'a>>,
    memo: &mut HashMap<String, (i32, Option<String>)>,
    depth: usize,
) -> (i32, Option<String>) {
    if let Some(x) = memo.get(k) {
        return x.clone();
    }
    let Some(v) = by.get(k) else { return (0, None) };
    let own = own_left(v);
    let open = done(v) || v.status != Status::Locked;
    let mut best: Option<(i32, String)> = None;
    if !open && depth < 64 {
        for p in v.mission.parents() {
            let pk = format!("{}:{p}", v.season.id);
            if !by.contains_key(&pk) {
                continue;
            }
            let (c, _) = wait(&pk, by, memo, depth + 1);
            if best.as_ref().is_none_or(|(b, _)| c < *b) {
                best = Some((c, pk));
            }
        }
    }
    let out = match best {
        Some((c, pk)) => (own + c, Some(pk)),
        None => (own, None),
    };
    memo.insert(k.to_string(), out.clone());
    out
}

/// The way back from each mission tracked: the mission it waits for on the path taken.
pub(crate) fn waits(missions: &Missions, goal_keys: &[String], now_s: i64) -> (BTreeSet<String>, HashMap<String, String>) {
    let views = missions.views(now_s);
    let by: HashMap<String, &View> = views.iter().flat_map(|(_, l)| l.iter()).map(|v| (key(v), v)).collect();
    let mut memo = HashMap::new();
    let mut out = BTreeSet::new();
    let mut before = HashMap::new();
    for g in goal_keys {
        let mut k = g.clone();
        while by.contains_key(&k) && out.insert(k.clone()) {
            let Some(p) = wait(&k, &by, &mut memo, 0).1 else { break };
            before.insert(k.clone(), p.clone());
            k = p;
        }
    }
    (out, before)
}

/// The missions on the way to the goals, every path: where two lead into a mission (either opens it), both, as far
/// back as they are not done; a mission open already needs nothing before it.
pub fn related(missions: &Missions, goal_keys: &[String], now_s: i64) -> BTreeSet<String> {
    let views = missions.views(now_s);
    let by: HashMap<String, &View> = views.iter().flat_map(|(_, l)| l.iter()).map(|v| (key(v), v)).collect();
    let mut out = BTreeSet::new();
    let mut todo: Vec<String> = goal_keys.to_vec();
    while let Some(k) = todo.pop() {
        let Some(v) = by.get(&k) else { continue };
        if done(v) && !goal_keys.contains(&k) {
            continue;
        }
        if !out.insert(k.clone()) || done(v) || v.status != Status::Locked {
            continue;
        }
        todo.extend(v.mission.parents().iter().map(|p| format!("{}:{p}", v.season.id)));
    }
    out
}

/// The missions tracked: the goals and every mission not done yet they need first (on the path taken where two
/// lead in).
pub fn needed(missions: &Missions, goal_keys: &[String], now_s: i64) -> BTreeSet<String> {
    waits(missions, goal_keys, now_s).0
}

/// "6-10" or "8.5-10" (a single number: that and harder).
pub(crate) fn range(t: &str) -> (f64, f64) {
    match t.split_once('-') {
        Some((a, b)) => (a.trim().parse().unwrap_or(0.0), b.trim().parse().unwrap_or(10.0)),
        None => (t.trim().parse().unwrap_or(0.0), 10.0),
    }
}

/// The steps to the goals; `difficulty`: each dungeon's rating; `pool`: the dungeons an objective asking for any
/// dungeon of a difficulty may take, the one to take first first (e.g. the most run).
/// `picks`: the dungeons picked to focus on, by objective (see [`choices`]). `bonuses`: the fame bonuses tracked, each
/// its name and the dungeons of its set still to do.
pub fn route(
    missions: &Missions,
    goal_keys: &[String],
    difficulty: &HashMap<String, f64>,
    pool: &[String],
    picks: &HashMap<String, Vec<String>>,
    bonuses: &[(String, Vec<String>)],
    now_s: i64,
) -> Vec<Step> {
    let views = missions.views(now_s);
    let by: HashMap<String, &View> = views.iter().flat_map(|(_, l)| l.iter()).map(|v| (key(v), v)).collect();
    let (tracked, before) = waits(missions, goal_keys, now_s);
    // the step a mission opens in: one after the mission it waits for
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
    let mut steps: BTreeMap<usize, Vec<&View>> = BTreeMap::new();
    for k in &tracked {
        let l = level_of(k);
        if let Some(v) = by.get(k) {
            steps.entry(l).or_default().push(v);
        }
    }
    let mut steps: Vec<Step> = steps
        .into_values()
        .map(|mut vs| {
            vs.sort_by_key(|v| (v.season.id, v.mission.id));
            let mut s = step(&vs, goal_keys, difficulty, pool, picks);
            s.after = vs.iter().filter_map(|v| before.get(&key(v)).map(|p| (key(v), p.clone()))).collect();
            s
        })
        .collect();
    // the fame bonuses: a dungeon the route runs anyway counts for them there (the goal shows in the last step with
    // one); the rest are run from the start
    if steps.is_empty() && !bonuses.is_empty() {
        steps.push(Step::default());
    }
    for (name, left) in bonuses {
        let bkey = crate::fame_bonus::route_key(name);
        let mut rest = Vec::new();
        let mut last = 0;
        for d in left {
            let p = crate::fame_bonus::plain(d);
            let hit = steps.iter_mut().enumerate().find_map(|(i, s)| {
                s.dungeons.iter_mut().find(|x| x.alt_of.is_none() && crate::fame_bonus::plain(&x.name) == p).map(|x| (i, x))
            });
            match hit {
                Some((i, x)) => {
                    if !x.keys.contains(&bkey) {
                        x.missions.push(name.clone());
                        x.keys.push(bkey.clone());
                    }
                    last = last.max(i);
                }
                None => rest.push(d.clone()),
            }
        }
        steps[last].missions.push((bkey.clone(), name.clone(), true));
        if left.is_empty() {
            steps[last].finished.push(name.clone());
        } else if !rest.is_empty() {
            steps[0].bonuses.push(BonusTask { key: bkey, name: name.clone(), dungeons: rest });
        }
    }
    steps
}

/// A dungeon an objective takes, the runs left, its time limit.
type Pick = (String, i32, Option<i32>);
/// An objective one of several dungeons will do: its mission, its id, each option with the runs it asks.
type ChoiceAsked = (String, String, Vec<(Pick, i32)>);

/// The step's dungeons of a difficulty (mission, lowest, highest, how many): what the planned dungeons cover, and
/// how many runs of any such dungeon are left on top. The narrowest range first: its runs count for every wider
/// range around it too.
fn range_tasks(
    need: &BTreeMap<String, RouteDungeon>,
    ranges: &[(String, f64, f64, i32)],
    difficulty: &HashMap<String, f64>,
) -> (Vec<RangeTask>, i32) {
    let mut order: Vec<&(String, f64, f64, i32)> = ranges.iter().collect();
    order.sort_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)));
    let within = |r: f64, lo: f64, hi: f64| r >= lo - 1e-9 && r <= hi + 1e-9;
    let mut generic: Vec<(f64, f64, i32)> = Vec::new();
    let mut out = Vec::new();
    for (mname, lo, hi, n) in order {
        let planned: i32 = need.values().filter(|d| difficulty.get(&d.name).is_some_and(|r| within(*r, *lo, *hi))).map(|d| d.runs).sum();
        let from_narrower: i32 = generic.iter().filter(|(a, b, _)| *a >= lo - 1e-9 && *b <= hi + 1e-9).map(|g| g.2).sum();
        let covered = (planned + from_narrower).min(*n);
        generic.push((*lo, *hi, n - covered));
        out.push(RangeTask { low: *lo, high: *hi, needed: *n, covered, mission: mname.clone() });
    }
    let left = generic.iter().map(|g| g.2).sum();
    (out, left)
}

fn step(
    vs: &[&View],
    goal_keys: &[String],
    difficulty: &HashMap<String, f64>,
    pool: &[String],
    picks: &HashMap<String, Vec<String>>,
) -> Step {
    let mut s = Step::default();
    let mut need: BTreeMap<String, RouteDungeon> = BTreeMap::new();
    // mission, objective id, its options with the runs each asks
    let mut choices: Vec<ChoiceAsked> = Vec::new();
    let mut ranges: Vec<(String, f64, f64, i32)> = Vec::new();
    let add = |need: &mut BTreeMap<String, RouteDungeon>, d: &str, runs: i32, mission: &str, under: Option<i32>| {
        let e = need.entry(d.to_string()).or_insert(RouteDungeon {
            name: d.to_string(),
            runs: 0,
            missions: Vec::new(),
            keys: Vec::new(),
            instead_of: Vec::new(),
            under: None,
            fills: Vec::new(),
            choice: None,
            alt_of: None,
        });
        e.runs = e.runs.max(runs);
        if !e.missions.iter().any(|m| m == mission) {
            e.missions.push(mission.to_string());
        }
        if under.is_some() {
            e.under = under;
        }
    };
    for v in vs {
        let mname = name(v);
        s.missions.push((key(v), mname.clone(), goal_keys.contains(&key(v))));
        if done(v) {
            if v.status == Status::Claimable {
                s.to_claim.push(mname);
            } else {
                s.finished.push(mname);
            }
            continue;
        }
        let m = v.mission;
        if m.complete(&v.progress).unwrap_or(false) {
            s.ready.push(mname);
            continue;
        }
        let asked = (need.len(), choices.len(), ranges.len(), s.others.len());
        for g in m.groups() {
            let left = |i: usize| m.conds[i].as_ref().map_or(0, |c| c.amount - v.progress.get(i).copied().unwrap_or(0));
            if g.iter().any(|&i| left(i) <= 0) {
                continue; // this objective is met
            }
            let mut dungeons = Vec::new();
            let mut asked: Vec<i32> = Vec::new();
            let mut texts = Vec::new();
            for &i in &g {
                let Some(c) = &m.conds[i] else { continue };
                match c.kind {
                    3 | 14 => {
                        dungeons.push((c.target_text(), left(i), c.time.filter(|_| c.kind == 14)));
                        asked.push(c.amount);
                    }
                    4 | 12 if g.len() == 1 => {
                        let (lo, hi) = range(&c.target_text());
                        ranges.push((mname.clone(), lo, hi, left(i)));
                    }
                    _ => {
                        let t = c.text();
                        texts.push(if left(i) < c.amount { format!("{t} ({} to go)", left(i)) } else { t });
                    }
                }
            }
            if !dungeons.is_empty() && texts.is_empty() {
                if dungeons.len() == 1 {
                    let (d, n, under) = &dungeons[0];
                    add(&mut need, d, *n, &mname, *under);
                } else {
                    let id = format!("{}#{}", key(v), g.first().copied().unwrap_or(0));
                    choices.push((mname.clone(), id, dungeons.into_iter().zip(asked).collect()));
                }
            } else if !texts.is_empty() || !dungeons.is_empty() {
                let mut all = texts;
                all.extend(dungeons.iter().map(|(d, n, _)| format!("Complete {n} {d}")));
                s.others.push((all.join(" or "), mname.clone()));
            }
        }
        // nothing more asked (and none new from it): its objectives are met
        if asked == (need.len(), choices.len(), ranges.len(), s.others.len()) && !need.values().any(|d| d.missions.contains(&mname)) {
            s.ready.push(mname);
        }
    }
    // the choices: what leaves the step the fewest runs in all (its difficulty ranges counted), on a tie the
    // dungeon run anyway (fewer places to go), then the fewest runs
    // (the dungeons you picked come first; with none picked, the route's own; any other option as far along as they
    // are shows with them, the one furthest along in front)
    for (mname, id, options) in choices {
        let cost = |o: &Pick| {
            let mut trial = need.clone();
            add(&mut trial, &o.0, o.1, &mname, o.2);
            let (_, generic) = range_tasks(&trial, &ranges, difficulty);
            trial.values().map(|d| d.runs).sum::<i32>() + generic
        };
        let picked: Vec<String> =
            picks.get(&id).map(|p| p.iter().filter(|n| options.iter().any(|(o, _)| &o.0 == *n)).cloned().collect()).unwrap_or_default();
        let base: Vec<&(Pick, i32)> = if picked.is_empty() {
            options.iter().min_by_key(|(o, _)| (cost(o), !need.contains_key(&o.0), o.1)).into_iter().collect()
        } else {
            options.iter().filter(|(o, _)| picked.contains(&o.0)).collect()
        };
        // the others as far along as the least of these (and begun) show too
        let progress = |(o, asked): &(Pick, i32)| asked - o.1;
        let least = base.iter().map(|o| progress(o)).min().unwrap_or(0);
        let in_base = |o: &(Pick, i32)| base.iter().any(|b| b.0.0 == o.0.0);
        let mut shown: Vec<&(Pick, i32)> = options.iter().filter(|o| in_base(o) || (progress(o) > 0 && progress(o) >= least)).collect();
        // the picked first (the one with fewest runs left in front: its runs count), then the others
        shown.sort_by_key(|o| (!in_base(o), o.0.1));
        let Some(((front, n, under), _)) = shown.first().map(|x| (*x).clone()) else { continue };
        let choice = Choice {
            id,
            options: options.iter().map(|((o, left, _), asked)| (o.clone(), *left, *asked)).collect(),
            picked,
            shown: shown.iter().map(|(o, _)| o.0.clone()).collect(),
            base: base.iter().map(|(o, _)| o.0.clone()).collect(),
        };
        // one box: the dungeon furthest along in front, the others shown in it
        add(&mut need, &front, n, &mname, under);
        if let Some(e) = need.get_mut(&front) {
            for (o, _) in &options {
                if !choice.shown.contains(&o.0) && !e.instead_of.contains(&o.0) {
                    e.instead_of.push(o.0.clone());
                }
            }
            e.choice = Some(choice);
        }
    }
    // what the difficulties still lack: a dungeon of that difficulty (one the step runs anyway, else the first of
    // the pool), the narrowest range first
    for _ in 0..32 {
        let (tasks, _) = range_tasks(&need, &ranges, difficulty);
        let Some(t) = tasks.iter().find(|t| t.covered < t.needed) else { break };
        let fits = |d: &str| difficulty.get(d).is_some_and(|r| *r >= t.low - 1e-9 && *r <= t.high + 1e-9);
        let pick = need.keys().find(|d| fits(d)).cloned().or_else(|| pool.iter().find(|d| fits(d)).cloned());
        let Some(d) = pick else { break };
        let others: Vec<String> = pool.iter().filter(|o| **o != d && fits(o)).take(3).cloned().collect();
        add(&mut need, &d, 0, &t.mission, None);
        let e = need.get_mut(&d).expect("just added");
        e.runs += t.needed - t.covered;
        e.fills.push((t.low, t.high));
        for o in others {
            if !e.instead_of.contains(&o) {
                e.instead_of.push(o);
            }
        }
    }
    s.ranges = range_tasks(&need, &ranges, difficulty).0;
    let mut ds: Vec<RouteDungeon> = need.into_values().collect();
    let key_of: HashMap<&str, &str> = s.missions.iter().map(|(k, n, _)| (n.as_str(), k.as_str())).collect();
    for d in &mut ds {
        d.keys = d.missions.iter().filter_map(|n| key_of.get(n.as_str()).map(|k| k.to_string())).collect();
    }
    ds.sort_by(|a, b| b.missions.len().cmp(&a.missions.len()).then(b.runs.cmp(&a.runs)).then(a.name.cmp(&b.name)));
    s.dungeons = ds;
    s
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

    fn missions() -> Missions {
        let season = Season {
            id: 9,
            name: Some("S".into()),
            current: 1,
            available: 1,
            end_date: 0,
            missions: vec![
                mission(1, "Start", "", vec![cond(3, "Snake Pit", 2)], None),
                // either one: the Snake Pit is run anyway next to it
                mission(2, "Crawl", "1", vec![cond(3, "Spider Den", 1), cond(3, "Snake Pit", 3)], Some("11")),
                mission(3, "Deep", "1", vec![cond(3, "Snake Pit", 2), cond(12, "1-3", 4)], None),
                mission(4, "End", "2,3", vec![cond(3, "Ocean Trench", 1), cond(1, "GOD", 75)], None),
                mission(5, "Other", "", vec![cond(3, "The Void", 9)], None),
            ],
            game_data: None,
        };
        let mut m = Missions { defs: Some(vec![season]), ..Default::default() };
        m.fetched = 1;
        m
    }

    #[test]
    fn tracks_what_a_goal_needs_in_steps() {
        let m = missions();
        // "End" opens after either "Crawl" or "Deep": the cheaper path (Crawl: one Spider Den) is taken
        let set = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<BTreeSet<String>>();
        assert_eq!(needed(&m, &["9:4".to_string()], 0), set(&["9:1", "9:2", "9:4"]));
        // shown: both paths
        assert_eq!(related(&m, &["9:4".to_string()], 0), set(&["9:1", "9:2", "9:3", "9:4"]));
        // tracking both paths' missions: they are open at the same time after "Start"
        let goals = vec!["9:2".to_string(), "9:3".to_string(), "9:4".to_string()];
        assert_eq!(needed(&m, &goals, 0), set(&["9:1", "9:2", "9:3", "9:4"]));
        let diff: HashMap<String, f64> = [("Snake Pit".to_string(), 2.0), ("Spider Den".to_string(), 3.5)].into_iter().collect();
        let pool = vec!["Spider Den".to_string()];
        let r = route(&m, &goals, &diff, &pool, &HashMap::new(), &[], 0);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].missions[0].1, "Start");
        // step two: 2 and 3 at the same time; the Snake Pit counts for both (and for the difficulty, below)
        let pit = &r[1].dungeons[0];
        assert_eq!((pit.name.as_str(), pit.runs, pit.missions.len()), ("Snake Pit", 4, 2));
        assert_eq!(pit.instead_of, vec!["Spider Den".to_string()]);
        // four of difficulty 1-3: the three Snake Pits count, one more of them (run anyway) fills it
        assert!(r[1].ranges.iter().all(|t| t.covered == t.needed));
        assert_eq!((r[1].dungeons[0].runs, r[1].dungeons[0].fills.clone()), (4, vec![(1.0, 3.0)]));
        assert_eq!(r[1].runs(), 4);
        // the goal last, with the rest it asks
        assert!(r[2].missions[0].2);
        assert_eq!(r[2].others, vec![("Defeat 75 God".to_string(), "End".to_string())]);
        // each mission and the one it waits for
        assert_eq!(r[2].after.get("9:4").map(String::as_str), Some("9:2"));
    }

    #[test]
    fn picks_where_one_of_several_will_do() {
        let m = missions();
        let goals = vec!["9:2".to_string()];
        // nothing picked: the Spider Den (one run) the route takes
        let r = route(&m, &goals, &HashMap::new(), &[], &HashMap::new(), &[], 0);
        let d = &r[1].dungeons[0];
        assert_eq!(d.name, "Spider Den");
        let c = d.choice.as_ref().unwrap();
        assert_eq!((c.id.as_str(), c.shown.clone()), ("9:2#0", vec!["Spider Den".to_string()]));
        // the Snake Pit picked: it is shown instead
        let picks = choices(&toggled_choice("", "9:2#0", "Snake Pit"));
        let r = route(&m, &goals, &HashMap::new(), &[], &picks, &[], 0);
        assert_eq!(r[1].dungeons[0].name, "Snake Pit");
        assert_eq!(toggled_choice("9:2#0=Snake Pit", "9:2#0", "Snake Pit"), "");
    }

    #[test]
    fn takes_in_fame_bonuses() {
        let m = missions();
        let goals = vec!["9:2".to_string()];
        // the Snake Pit runs anyway (step one): it counts there; the Pirate Cave is run from the start
        let bonus = vec![("First Steps".to_string(), vec!["Snake Pit".to_string(), "Pirate Cave".to_string()])];
        let r = route(&m, &goals, &HashMap::new(), &[], &HashMap::new(), &bonus, 0);
        assert!(r[0].dungeons.iter().any(|d| d.name == "Snake Pit" && d.keys.contains(&"bonus:First Steps".to_string())));
        assert_eq!(r[0].bonuses[0].dungeons, vec!["Pirate Cave".to_string()]);
        assert!(r[0].missions.iter().any(|(k, _, g)| k == "bonus:First Steps" && *g));
        // nothing else tracked: a step of its own
        let r = route(&m, &[], &HashMap::new(), &[], &HashMap::new(), &bonus, 0);
        assert_eq!((r.len(), r[0].runs()), (1, 2));
    }

    #[test]
    fn toggles_keeping_the_colours() {
        assert_eq!(toggled("", "9:4"), "9:4@0");
        let two = toggled("9:4@0", "9:5");
        assert_eq!(two, "9:4@0,9:5@1");
        // the first gone: the second keeps its colour, a new one takes the free one
        let one = toggled(&two, "9:4");
        assert_eq!(one, "9:5@1");
        assert_eq!(toggled(&one, "9:6"), "9:5@1,9:6@0");
        assert_eq!(goals("9:5@1,9:6@0"), vec!["9:5".to_string(), "9:6".to_string()]);
        // as saved before colours were
        assert_eq!(tracked("9:4,9:5"), vec![("9:4".to_string(), 0), ("9:5".to_string(), 1)]);
    }
}
