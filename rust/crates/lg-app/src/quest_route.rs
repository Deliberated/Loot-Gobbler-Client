//! The missions you track and the way to them: the settings holding the goals and the dungeons picked where one of
//! several will do, and every mission a goal needs first (recursively, its parents' parents too). Where two paths lead
//! into a mission (either one opens it), the one with fewer runs left all the way back is taken. The route itself is
//! drawn from [`crate::quest_graph`].

use crate::missions::{Missions, Status, View};
use std::collections::{BTreeSet, HashMap};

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

/// The setting remembering the tracked missions from before "Mark current" was switched on (its value after a "=",
/// so an empty selection is remembered too); empty while it is off.
pub const MARK_KEY: &str = "trackedBeforeMark";

/// The selection remembered by "Mark current" in its setting's value: None while it is off.
pub fn remembered(mark: &str) -> Option<&str> {
    mark.strip_prefix('=')
}

/// "Mark current" switched on: the tracked missions with every mission you can do now added (each new one in a free
/// colour), and the setting remembering the selection from before.
pub fn mark_current(value: &str, current: &[String]) -> (String, String) {
    let have = goals(value);
    let mut v = value.to_string();
    for k in current {
        if !have.contains(k) {
            v = toggled(&v, k);
        }
    }
    (v, format!("={value}"))
}

/// The missions "Mark current" has seen you able to do while on ("season:mission,..."): each is added once, so one you
/// take off stays off.
pub const MARK_SEEN_KEY: &str = "markCurrentSeen";

/// "Mark current" left on: missions you can do now that it has not added before are tracked; nothing is ever taken
/// off (what you track or untrack yourself stays so). The new tracked value and seen list, when they changed.
pub fn keep_current(value: &str, seen: &str, current: &[String]) -> Option<(String, String)> {
    let known: Vec<&str> = seen.split(',').filter(|k| !k.is_empty()).collect();
    let new: Vec<&String> = current.iter().filter(|k| !known.contains(&k.as_str())).collect();
    if new.is_empty() {
        return None;
    }
    let have = goals(value);
    let mut v = value.to_string();
    for k in &new {
        if !have.contains(k) {
            v = toggled(&v, k);
        }
    }
    let mut all: Vec<String> = known.iter().map(|k| k.to_string()).collect();
    all.extend(new.into_iter().cloned());
    Some((v, all.join(",")))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::missions::{Cond, Mission, Season};
    use lg_world::json::Json;

    #[test]
    fn kept_up_while_marked_only_adding() {
        // on with 1:2 current (seen); you track 1:9 and take 1:2 off yourself
        let v = "1:9@0";
        assert_eq!(keep_current(v, "1:2", &["1:2".to_string()]), None, "nothing new: untouched, 1:2 stays off");
        // 1:7 opens: added; 1:9 (yours) stays
        let (v, seen) = keep_current(v, "1:2", &["1:2".to_string(), "1:7".to_string()]).unwrap();
        let g = goals(&v);
        assert!(g.contains(&"1:9".to_string()) && g.contains(&"1:7".to_string()) && !g.contains(&"1:2".to_string()));
        assert_eq!(seen, "1:2,1:7");
    }

    #[test]
    fn marks_the_current_missions_and_remembers_the_selection() {
        let current = vec!["1:2".to_string(), "1:5".to_string()];
        let (v, mark) = mark_current("1:5@0,1:9@2", &current);
        // the tracked ones keep their colours; the new one takes the first free colour
        assert_eq!(v, "1:5@0,1:9@2,1:2@1");
        assert_eq!(remembered(&mark), Some("1:5@0,1:9@2"));
        // nothing tracked before: an empty selection is remembered, not "off"
        let (v, mark) = mark_current("", &current);
        assert_eq!(v, "1:2@0,1:5@1");
        assert_eq!(remembered(&mark), Some(""));
        assert_eq!(remembered(""), None);
    }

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
    fn takes_the_cheaper_of_two_paths() {
        let m = missions();
        // "End" opens after either "Crawl" or "Deep": the cheaper path (Crawl: one Spider Den) is taken
        let set = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<BTreeSet<String>>();
        assert_eq!(needed(&m, &["9:4".to_string()], 0), set(&["9:1", "9:2", "9:4"]));
        // shown: both paths
        assert_eq!(related(&m, &["9:4".to_string()], 0), set(&["9:1", "9:2", "9:3", "9:4"]));
        // tracking both paths' missions: they are open at the same time after "Start"
        let goals = vec!["9:2".to_string(), "9:3".to_string(), "9:4".to_string()];
        assert_eq!(needed(&m, &goals, 0), set(&["9:1", "9:2", "9:3", "9:4"]));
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
