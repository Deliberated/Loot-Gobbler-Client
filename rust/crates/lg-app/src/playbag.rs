//! The playbag: what the app understands of the player from the dungeons it saw them run (beta). It is a background
//! picture of a player, not of a character: which dungeons they ever completed (on any character, since the sniffer
//! first ran), how hard the dungeons they complete are on average (their last 100) and at their peak, where they die,
//! how each dungeon goes for them (its last 50 runs), which classes they play and the most fame one of their
//! characters ever reached (their potential). The app uses it to suggest what fits the player; it is synced to the
//! Loot Gobbler server like the other records, so that later the gobblers can learn from each other's playbags.
//!
//! It is worked out from the dungeon visits and the characters whenever they change and kept in `playbag.json`.
//! Merging never loses a dungeon once completed; the latest runs follow the visits this app has (the server's or
//! another PC's only fill in what it does not have).
//!
//! The most visited dungeon and the loot are not kept: see [`most_visited`] and [`loot`] (the page asks them over
//! all the data, whatever the account bar's scope and season).

use std::collections::{BTreeMap, HashMap};

use lg_world::json::{self, Json};

use crate::characters::Characters;
use crate::collection::{Collection, LootFilter};
use crate::dps_history::DpsHistory;
use crate::dungeon_visits::{self, DungeonVisits, Visit};

/// The file it is kept in.
pub const FILE: &str = "playbag.json";
/// How many completed dungeons the average difficulty is taken over.
pub const RECENT: usize = 100;
/// How many of each dungeon's latest runs its statistics are taken over.
pub const LAST_RUNS: u32 = 50;
/// The fewest runs with hits known for a dungeon to be the player's best.
const BEST_MIN_RUNS: u32 = 3;
/// The version of the document's shape.
/// 3: a run through the Oryx chain counts as the part left from; older counts are not taken over.
/// 4: the Shatters count as completed only with the Forgotten King killed; older Shatters clears are dropped.
const VERSION: i32 = 4;

/// A dungeon's latest runs (at most [`LAST_RUNS`]): how they went.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Last {
    pub runs: u32,
    pub clears: u32,
    pub deaths: u32,
    /// The time spent in them, all together (ms).
    pub time_ms: i64,
    /// Of them, those whose hits are known (the sniffer ran from the start), the hits taken and their damage.
    pub hit_runs: u32,
    pub hits: u32,
    pub damage: i64,
}

impl Last {
    pub fn avg_time_ms(&self) -> Option<i64> {
        (self.runs > 0).then(|| self.time_ms / i64::from(self.runs))
    }

    pub fn avg_hits(&self) -> Option<f64> {
        (self.hit_runs > 0).then(|| f64::from(self.hits) / f64::from(self.hit_runs))
    }

    pub fn avg_damage(&self) -> Option<f64> {
        (self.hit_runs > 0).then(|| self.damage as f64 / f64::from(self.hit_runs))
    }
}

/// A dungeon as the player knows it: how often they entered, completed and died in it (on any character) and when,
/// and its latest runs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dungeon {
    pub runs: u32,
    pub clears: u32,
    pub deaths: u32,
    /// When they first entered it (ms), 0 = not known.
    pub first: i64,
    /// When they last completed it (ms), 0 = never.
    pub last_clear: i64,
    pub last: Last,
}

/// A whole hundred of completed dungeons: when its first and last ones were entered (ms), their average difficulty, and the
/// dungeon that pulled it most above and the one most below the hundred before (the first hundred: its own average).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Block {
    /// When its first and its last dungeon were entered (ms).
    pub start: i64,
    pub end: i64,
    pub average: f64,
    pub up: Option<Mover>,
    pub down: Option<Mover>,
}

/// A dungeon that pulled a hundred's average, and how many of the hundred's runs it had.
#[derive(Debug, Clone, PartialEq)]
pub struct Mover {
    pub dungeon: String,
    pub runs: u32,
}

/// The dungeon among `clears` (dungeon, difficulty) that pulled their average most above `base`, and the one most
/// below: each dungeon's pull is how far its runs stand from `base`, summed.
fn movers<'a>(clears: impl Iterator<Item = (&'a str, f64)>, base: f64) -> (Option<Mover>, Option<Mover>) {
    let mut pull: BTreeMap<&str, (f64, u32)> = BTreeMap::new();
    for (d, x) in clears {
        let e = pull.entry(d).or_default();
        e.0 += x - base;
        e.1 += 1;
    }
    let mover = |(d, (_, runs)): (&&str, &(f64, u32))| Mover { dungeon: d.to_string(), runs: *runs };
    let up = pull.iter().filter(|x| x.1.0 > 1e-9).max_by(|a, b| a.1.0.total_cmp(&b.1.0).then(b.0.cmp(a.0))).map(mover);
    let down = pull.iter().filter(|x| x.1.0 < -1e-9).min_by(|a, b| a.1.0.total_cmp(&b.1.0).then(a.0.cmp(b.0))).map(mover);
    (up, down)
}

/// A completed dungeon among the latest: which, when it was entered, how hard the game rates it.
#[derive(Debug, Clone, PartialEq)]
pub struct Clear {
    pub dungeon: String,
    pub start: i64,
    pub difficulty: f64,
}

#[derive(Debug, Default)]
pub struct Playbag {
    /// Its file should be written (and the change synced).
    pub dirty: bool,
    /// Every dungeon the player was seen in, by its name.
    pub dungeons: BTreeMap<String, Dungeon>,
    /// The latest completed dungeons with a difficulty, newest first, at most [`RECENT`].
    pub recent: Vec<Clear>,
    /// The time played per class (ms), by the class's name.
    pub classes: BTreeMap<String, i64>,
    /// The most fame one character ever reached, and its class: the player's potential.
    pub potential: i64,
    pub potential_class: String,
    /// The average difficulty of each whole hundred of completed dungeons, oldest first: when its last one was
    /// entered, and the average. A point is added with every hundred more.
    pub blocks: Vec<Block>,
    /// What it was last worked out from (the visits: how many, the newest's start, how many hidden, how many runs
    /// the boss fights come from; the characters: how many, their readings, their fame): a change works it out again.
    seen: Option<[i64; 7]>,
}

/// The Oryx chain in its order: a run through it counts only as the part left from (see [`led_on`]).
pub const ORYX_CHAIN: [&str; 4] = ["Oryx's Castle", "Oryx's Chamber", "Wine Cellar", "Oryx's Sanctuary"];
/// The most time between leaving a part of the chain and entering a later one for both to be one run.
const CHAIN_GAP_MS: i64 = 5 * 60_000;

/// Where the dungeon stands in the [`ORYX_CHAIN`], if it is in it.
fn chain_stage(dungeon: &str) -> Option<usize> {
    let p = crate::fame_bonus::plain(dungeon);
    ORYX_CHAIN.iter().position(|d| crate::fame_bonus::plain(d) == p)
}

/// For each of `visits` (newest first): whether it is a part of the Oryx chain the player went on from to a later
/// part (entered within [`CHAIN_GAP_MS`] of leaving it, the next visit). Such a part counts only as completed: the
/// run counts as the part they left from (Castle, Chamber and Wine Cellar left at the Wine Cellar: a Wine Cellar).
pub fn led_on(visits: &[&Visit]) -> Vec<bool> {
    visits
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let (Some(stage), Some(next)) = (chain_stage(&v.dungeon), i.checked_sub(1).map(|j| visits[j])) else { return false };
            let end = v.start + v.duration_ms.max(0);
            chain_stage(&next.dungeon).is_some_and(|n| n > stage) && next.start >= v.start && next.start - end <= CHAIN_GAP_MS
        })
        .collect()
}

/// A visit's hits are known: the sniffer ran from its start and kept them.
fn hits_known(v: &Visit) -> bool {
    !v.late && (v.max_hp > 0 || !v.hit_time.is_empty())
}

impl Playbag {
    /// The kept one (`playbag.json`), if any.
    pub fn load(dir: &std::path::Path) -> Playbag {
        std::fs::read_to_string(dir.join(FILE))
            .ok()
            .and_then(|t| json::parse(&t).ok())
            .map_or_else(Playbag::default, |j| Playbag::from_json(&j))
    }

    fn from_json(root: &Json) -> Playbag {
        let mut p = Playbag::default();
        let num = |v: Option<&Json>| v.and_then(|x| x.as_string().ok()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        if let Some(Json::Object(ds)) = root.get("dungeons") {
            for (name, d) in ds {
                let l = d.get("last");
                let l = |k: &str| num(l.and_then(|l| l.get(k)));
                p.dungeons.insert(
                    name.clone(),
                    Dungeon {
                        runs: num(d.get("runs")) as u32,
                        clears: num(d.get("clears")) as u32,
                        deaths: num(d.get("deaths")) as u32,
                        first: num(d.get("first")) as i64,
                        last_clear: num(d.get("lastClear")) as i64,
                        last: Last {
                            runs: l("runs") as u32,
                            clears: l("clears") as u32,
                            deaths: l("deaths") as u32,
                            time_ms: l("timeMs") as i64,
                            hit_runs: l("hitRuns") as u32,
                            hits: l("hits") as u32,
                            damage: l("damage") as i64,
                        },
                    },
                );
            }
        }
        if let Some(Json::Array(rs)) = root.get("recent") {
            for r in rs {
                let Some(dungeon) = r.get("dungeon").and_then(|d| d.as_string().ok()) else { continue };
                p.recent.push(Clear { dungeon, start: num(r.get("start")) as i64, difficulty: num(r.get("difficulty")) });
            }
            p.recent.sort_by_key(|c| std::cmp::Reverse(c.start));
            p.recent.truncate(RECENT);
        }
        // counted before the Oryx chain rule: only what was completed (and since when) is taken over
        if (num(root.get("version")) as i32) < 3 {
            p.recent.clear();
            for d in p.dungeons.values_mut() {
                *d = Dungeon { first: d.first, last_clear: d.last_clear, ..Dungeon::default() };
            }
        }
        // counted before the Shatters rule (its minibosses alone were taken as completed): its clears are dropped,
        // the app's own visits count them again
        if (num(root.get("version")) as i32) < 4 {
            let shatters = crate::fame_bonus::plain("The Shatters");
            for (name, d) in p.dungeons.iter_mut() {
                if crate::fame_bonus::plain(name) == shatters {
                    d.clears = 0;
                    d.last_clear = 0;
                    d.last.clears = 0;
                }
            }
            p.recent.retain(|c| crate::fame_bonus::plain(&c.dungeon) != shatters);
        }
        if let Some(Json::Object(cs)) = root.get("classes") {
            for (name, ms) in cs {
                p.classes.insert(name.clone(), num(Some(ms)) as i64);
            }
        }
        if let Some(pot) = root.get("potential") {
            p.potential = num(pot.get("fame")) as i64;
            p.potential_class = pot.get("class").and_then(|c| c.as_string().ok()).unwrap_or_default();
        }
        if let Some(Json::Array(bs)) = root.get("blocks") {
            let mover = |v: Option<&Json>| {
                let v = v?;
                Some(Mover { dungeon: v.get("dungeon")?.as_string().ok()?, runs: num(v.get("runs")) as u32 })
            };
            p.blocks = bs
                .iter()
                .map(|b| Block {
                    start: num(b.get("start")) as i64,
                    end: num(b.get("end")) as i64,
                    average: num(b.get("average")),
                    up: mover(b.get("up")),
                    down: mover(b.get("down")),
                })
                .collect();
        }
        p
    }

    /// The file's (and the server document's) text.
    pub fn json(&self) -> String {
        let n = |v: i64| Json::Number(v.to_string());
        let o = |pairs: Vec<(&str, Json)>| Json::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
        let dungeons = self
            .dungeons
            .iter()
            .map(|(name, d)| {
                let l = &d.last;
                let last = o(vec![
                    ("runs", n(i64::from(l.runs))),
                    ("clears", n(i64::from(l.clears))),
                    ("deaths", n(i64::from(l.deaths))),
                    ("timeMs", n(l.time_ms)),
                    ("hitRuns", n(i64::from(l.hit_runs))),
                    ("hits", n(i64::from(l.hits))),
                    ("damage", n(l.damage)),
                ]);
                let d = o(vec![
                    ("runs", n(i64::from(d.runs))),
                    ("clears", n(i64::from(d.clears))),
                    ("deaths", n(i64::from(d.deaths))),
                    ("first", n(d.first)),
                    ("lastClear", n(d.last_clear)),
                    ("last", last),
                ]);
                (name.clone(), d)
            })
            .collect();
        let recent = self
            .recent
            .iter()
            .map(|c| {
                o(vec![
                    ("dungeon", Json::String(c.dungeon.clone())),
                    ("start", n(c.start)),
                    ("difficulty", Json::Number(c.difficulty.to_string())),
                ])
            })
            .collect();
        let classes = self.classes.iter().map(|(k, v)| (k.clone(), n(*v))).collect();
        let average = self.average().map_or(Json::Null, |a| Json::Number(format!("{a:.2}")));
        let peak = self.peak().map_or(Json::Null, |a| Json::Number(a.to_string()));
        o(vec![
            ("version", Json::Number(VERSION.to_string())),
            // worked out from the rest, for whoever reads the document without working it out again
            ("average", average),
            ("peak", peak),
            ("potential", o(vec![("fame", n(self.potential)), ("class", Json::String(self.potential_class.clone()))])),
            ("classes", Json::Object(classes)),
            ("dungeons", Json::Object(dungeons)),
            ("recent", Json::Array(recent)),
            (
                "blocks",
                Json::Array(
                    self.blocks
                        .iter()
                        .map(|b| {
                            let mover = |m: &Option<Mover>| {
                                m.as_ref().map_or(Json::Null, |m| {
                                    o(vec![("dungeon", Json::String(m.dungeon.clone())), ("runs", n(i64::from(m.runs)))])
                                })
                            };
                            o(vec![
                                ("start", n(b.start)),
                                ("end", n(b.end)),
                                ("average", Json::Number(format!("{:.3}", b.average))),
                                ("up", mover(&b.up)),
                                ("down", mover(&b.down)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
        .write()
    }

    /// Worked out again from the visits and characters if they changed since. True if it changed.
    pub fn refresh(&mut self, visits: &DungeonVisits, history: &DpsHistory, chars: &Characters, data: &lg_gamedata::GameData) -> bool {
        let seen = [
            visits.visits.len() as i64,
            visits.visits.first().map_or(0, |v| v.start),
            visits.visits.iter().filter(|v| v.hidden).count() as i64,
            history.runs.len() as i64,
            chars.all().count() as i64,
            chars.all().map(|c| c.samples.len() as i64).sum(),
            chars.all().map(|c| c.fame).sum(),
        ];
        if self.seen == Some(seen) {
            return false;
        }
        self.seen = Some(seen);
        // the visits newest first, as kept; a part of the Oryx chain gone on from counts only as completed
        let shown: Vec<&Visit> = visits.visits.iter().filter(|v| !v.hidden).collect();
        let chained = led_on(&shown);
        let mut fresh = Playbag::of(shown.iter().zip(chained).map(|(v, chained)| Run {
            chained,
            dungeon: &v.dungeon,
            start: v.start,
            done: dungeon_visits::completed(v, history, data) == Some(true),
            died: v.died_at >= 0,
            duration_ms: v.duration_ms,
            hits: hits_known(v).then(|| (v.hit_time.len() as u32, v.hit_damage.iter().map(|d| i64::from(*d)).sum())),
            difficulty: data.difficulty.get(&v.dungeon).copied().unwrap_or(0.0),
        }));
        for c in chars.all() {
            let played: i64 = Characters::sessions(c, 0).iter().map(|s| s.duration_ms()).sum();
            if played > 0 && !c.class_name.is_empty() {
                *fresh.classes.entry(c.class_name.clone()).or_default() += played;
            }
            let fame = c.samples.iter().map(|s| s.fame).fold(c.fame, i64::max);
            if fame > fresh.potential {
                fresh.potential = fame;
                fresh.potential_class = c.class_name.clone();
            }
        }
        let changed = self.take(fresh, true);
        self.dirty |= changed;
        changed
    }

    /// A playbag of these runs, newest first.
    fn of<'a>(runs: impl Iterator<Item = Run<'a>>) -> Playbag {
        let mut p = Playbag::default();
        // every completed dungeon with a difficulty, for the hundreds
        let mut clears: Vec<(i64, f64, &str)> = Vec::new();
        for r in runs {
            let d = p.dungeons.entry(r.dungeon.to_string()).or_default();
            if d.first == 0 || (r.start > 0 && r.start < d.first) {
                d.first = r.start;
            }
            if r.chained {
                // gone on from: completed, but the run is the later part's
                d.last_clear = d.last_clear.max(r.start);
                continue;
            }
            d.runs += 1;
            if r.died {
                d.deaths += 1;
            }
            if r.done {
                d.clears += 1;
                d.last_clear = d.last_clear.max(r.start);
                if r.difficulty > 0.0 {
                    p.recent.push(Clear { dungeon: r.dungeon.to_string(), start: r.start, difficulty: r.difficulty });
                    clears.push((r.start, r.difficulty, r.dungeon));
                }
            }
            let l = &mut d.last;
            if l.runs < LAST_RUNS {
                l.runs += 1;
                l.clears += u32::from(r.done);
                l.deaths += u32::from(r.died);
                l.time_ms += r.duration_ms.max(0);
                if let Some((hits, damage)) = r.hits {
                    l.hit_runs += 1;
                    l.hits += hits;
                    l.damage += damage;
                }
            }
        }
        p.recent.sort_by_key(|c| std::cmp::Reverse(c.start));
        p.recent.truncate(RECENT);
        clears.sort_by_key(|c| c.0);
        let mut before: Option<f64> = None;
        for c in clears.as_chunks::<RECENT>().0 {
            let average = c.iter().map(|x| x.1).sum::<f64>() / RECENT as f64;
            let (up, down) = movers(c.iter().map(|x| (x.2, x.1)), before.unwrap_or(average));
            p.blocks.push(Block { start: c[0].0, end: c[RECENT - 1].0, average, up, down });
            before = Some(average);
        }
        p
    }

    /// Another playbag taken in: each dungeon the larger counts and the wider times, each class the longer play,
    /// the higher potential. The latest runs: with `ours` the other's are this app's own (worked out from its
    /// visits) and replace these, else the other's only fill in what these do not have. True if anything changed.
    fn take(&mut self, other: Playbag, ours: bool) -> bool {
        let mut changed = false;
        for (name, t) in other.dungeons {
            let mine = self.dungeons.entry(name).or_default();
            let before = mine.clone();
            mine.runs = mine.runs.max(t.runs);
            mine.clears = mine.clears.max(t.clears);
            mine.deaths = mine.deaths.max(t.deaths);
            if t.first > 0 && (mine.first == 0 || t.first < mine.first) {
                mine.first = t.first;
            }
            mine.last_clear = mine.last_clear.max(t.last_clear);
            if ours || mine.last.runs == 0 {
                mine.last = t.last;
            }
            changed |= *mine != before;
        }
        let (newer, older) = if ours { (other.recent, std::mem::take(&mut self.recent)) } else { (self.recent.clone(), other.recent) };
        let oldest = newer.last().map_or(i64::MAX, |c| c.start);
        let mut recent = newer;
        recent.extend(older.into_iter().filter(|c| c.start < oldest));
        recent.sort_by_key(|c| std::cmp::Reverse(c.start));
        recent.dedup_by_key(|c| c.start);
        recent.truncate(RECENT);
        changed |= recent != self.recent;
        self.recent = recent;
        for (class, ms) in other.classes {
            let mine = self.classes.entry(class).or_default();
            if ms > *mine {
                *mine = ms;
                changed = true;
            }
        }
        if other.potential > self.potential {
            self.potential = other.potential;
            self.potential_class = other.potential_class;
            changed = true;
        }
        // the hundreds: the longer history (this app's own when as long: its visits are what they come from)
        if other.blocks.len() > self.blocks.len() || (ours && other.blocks.len() == self.blocks.len() && other.blocks != self.blocks) {
            self.blocks = other.blocks;
            changed = true;
        }
        changed
    }

    /// The server's (or another PC's) document merged in. True if anything changed.
    pub fn merge_sync(&mut self, remote: &Json) -> bool {
        let Json::Object(_) = remote else { return false };
        let changed = self.take(Playbag::from_json(remote), false);
        self.dirty |= changed;
        changed
    }

    /// The average difficulty of the latest completed dungeons (at most [`RECENT`]); None: none completed yet.
    pub fn average(&self) -> Option<f64> {
        (!self.recent.is_empty()).then(|| self.recent.iter().map(|c| c.difficulty).sum::<f64>() / self.recent.len() as f64)
    }

    /// The hundred under way: how many completed dungeons since the last whole hundred, and that hundred so far as a
    /// block (its end the latest one's start; `None` before the first, or right on a whole hundred).
    pub fn forecast(&self) -> Option<(usize, Block)> {
        let since = self.blocks.last().map_or(i64::MIN, |b| b.end);
        let open: Vec<&Clear> = self.recent.iter().filter(|c| c.start > since).collect();
        if open.is_empty() {
            return None;
        }
        let average = open.iter().map(|c| c.difficulty).sum::<f64>() / open.len() as f64;
        let base = self.blocks.last().map_or(average, |b| b.average);
        let (up, down) = movers(open.iter().map(|c| (c.dungeon.as_str(), c.difficulty)), base);
        let start = open.iter().map(|c| c.start).min().unwrap_or(0);
        Some((open.len(), Block { start, end: open.iter().map(|c| c.start).max().unwrap_or(0), average, up, down }))
    }

    /// The hardest of the latest completed dungeons.
    pub fn peak(&self) -> Option<f64> {
        self.recent.iter().map(|c| c.difficulty).reduce(f64::max)
    }

    /// Whether the player ever completed the dungeon (on any character, as far as the app saw); names are matched
    /// loosely (case, apostrophes).
    pub fn completed(&self, dungeon: &str) -> bool {
        self.find(dungeon).is_some_and(|d| d.clears > 0 || d.last_clear > 0)
    }

    /// The dungeon by its name, matched loosely.
    pub fn find(&self, dungeon: &str) -> Option<&Dungeon> {
        let p = crate::fame_bonus::plain(dungeon);
        self.dungeons.iter().find(|(n, _)| crate::fame_bonus::plain(n) == p).map(|(_, d)| d)
    }

    /// How many different dungeons the player ever completed.
    pub fn completed_count(&self) -> usize {
        self.dungeons.values().filter(|d| d.clears > 0 || d.last_clear > 0).count()
    }

    /// The dungeon the player died in most, and how often (ties: the one entered more, then by name).
    pub fn death_dungeon(&self) -> Option<(&str, u32)> {
        self.dungeons
            .iter()
            .filter(|(_, d)| d.deaths > 0)
            .max_by(|a, b| a.1.deaths.cmp(&b.1.deaths).then(a.1.runs.cmp(&b.1.runs)).then(b.0.cmp(a.0)))
            .map(|(n, d)| (n.as_str(), d.deaths))
    }

    /// The `n` dungeons entered most, most first.
    pub fn top_dungeons(&self, n: usize) -> Vec<(&str, u32)> {
        let mut all: Vec<(&str, u32)> = self.dungeons.iter().map(|(k, d)| (k.as_str(), d.runs)).filter(|x| x.1 > 0).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        all.truncate(n);
        all
    }

    /// The `n` classes played longest (ms), longest first.
    pub fn top_classes(&self, n: usize) -> Vec<(&str, i64)> {
        let mut all: Vec<(&str, i64)> = self.classes.iter().map(|(k, v)| (k.as_str(), *v)).filter(|x| x.1 > 0).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        all.truncate(n);
        all
    }

    /// The player's best dungeon: of those completed at least [`BEST_MIN_RUNS`] times in their latest runs with hits
    /// known, at the player's level (difficulty at least their average, rounded down; none there: any), the one with
    /// the fewest hits taken per run (ties: the harder). Its name and those hits.
    pub fn best_dungeon(&self, difficulty: &HashMap<String, f64>) -> Option<(&str, f64)> {
        let floor = self.average().map_or(0.0, f64::floor);
        let candidates = |min: f64| {
            self.dungeons
                .iter()
                .filter(|(_, d)| d.last.clears >= BEST_MIN_RUNS && d.last.hit_runs >= BEST_MIN_RUNS)
                .filter_map(|(n, d)| {
                    let diff = difficulty.get(n).copied().unwrap_or(0.0);
                    (diff > 0.0 && diff >= min).then(|| (n.as_str(), d.last.avg_hits().unwrap_or(f64::MAX), diff))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2)).then(a.0.cmp(b.0)))
                .map(|(n, h, _)| (n, h))
        };
        candidates(floor).or_else(|| candidates(0.0))
    }

    /// The hardest dungeons the player entered but never completed (with a difficulty), hardest first (ties: the
    /// one entered more): at most `n`, each with its difficulty and how often they entered it.
    pub fn hardest_not_completed(&self, difficulty: &HashMap<String, f64>, n: usize) -> Vec<(&str, f64, u32)> {
        let mut out: Vec<(&str, f64, u32)> = self
            .dungeons
            .iter()
            .filter(|(name, d)| d.runs > 0 && !self.completed(name))
            .filter_map(|(name, d)| difficulty.get(name).copied().filter(|x| *x > 0.0).map(|x| (name.as_str(), x, d.runs)))
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(b.0)));
        out.truncate(n);
        out
    }

    /// The dungeons with a difficulty and their latest runs, the hardest first, then the less damage taken per run
    /// the better (not known: last).
    pub fn by_difficulty(&self, difficulty: &HashMap<String, f64>) -> Vec<(&str, f64, &Dungeon)> {
        let mut out: Vec<(&str, f64, &Dungeon)> = self
            .dungeons
            .iter()
            .filter(|(_, d)| d.last.runs > 0)
            .filter_map(|(n, d)| difficulty.get(n).copied().filter(|x| *x > 0.0).map(|x| (n.as_str(), x, d)))
            .collect();
        out.sort_by(|a, b| {
            let dmg = |d: &Dungeon| d.last.avg_damage().unwrap_or(f64::MAX);
            b.1.total_cmp(&a.1).then(dmg(a.2).total_cmp(&dmg(b.2))).then(a.0.cmp(b.0))
        });
        out
    }
}

/// A run as the playbag needs it.
struct Run<'a> {
    /// A part of the Oryx chain gone on from (see [`led_on`]).
    chained: bool,
    dungeon: &'a str,
    start: i64,
    done: bool,
    died: bool,
    duration_ms: i64,
    /// The hits taken and their damage, if known.
    hits: Option<(u32, i64)>,
    difficulty: f64,
}

/// A dungeon within a hundred of your dungeons: summed so they can be added up further (clusters).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WindowRow {
    pub dungeon: String,
    /// Runs entered.
    pub runs: u32,
    /// Your share of its main boss's life (%), summed over the fights kept, and how many.
    pub dealt: f64,
    pub fights: u32,
    /// The hits taken, over the runs with the hits known, and those runs' time (ms).
    pub hits: u32,
    pub hit_runs: u32,
    pub hit_ms: i64,
}

/// A hundred of your dungeons (oldest first; the last maybe not full yet): its place, from when to when (ms; to the
/// next hundred's start), and its dungeons.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Window {
    pub index: usize,
    pub full: bool,
    pub start: i64,
    pub end: i64,
    pub rows: Vec<WindowRow>,
}

impl Window {
    /// The hits taken per run over the runs with the hits known, if any.
    pub fn hits_per_run(&self) -> Option<f64> {
        let (hits, runs) = self.rows.iter().fold((0u32, 0u32), |a, r| (a.0 + r.hits, a.1 + r.hit_runs));
        (runs > 0).then(|| f64::from(hits) / f64::from(runs))
    }
}

/// Your dungeons in hundreds (see [`Window`]): the visits shown, oldest first, a hundred at a time; the boss fights
/// kept go to the hundred they started in.
pub fn windows(visits: &DungeonVisits, dps: &crate::dps_history::DpsHistory) -> Vec<Window> {
    let mut shown: Vec<&Visit> = visits.visits.iter().filter(|v| !v.hidden).collect();
    shown.sort_by_key(|v| v.start);
    let chunks: Vec<&[&Visit]> = shown.chunks(100).collect();
    let mut out: Vec<Window> = Vec::new();
    for (i, c) in chunks.iter().enumerate() {
        let start = if i == 0 { i64::MIN } else { c[0].start };
        let end = chunks.get(i + 1).map_or(i64::MAX, |n| n[0].start);
        let mut rows: BTreeMap<&str, WindowRow> = BTreeMap::new();
        for v in c.iter() {
            let r = rows.entry(v.dungeon.as_str()).or_insert_with(|| WindowRow { dungeon: v.dungeon.clone(), ..Default::default() });
            r.runs += 1;
            if hits_known(v) {
                r.hits += v.hit_time.len() as u32;
                r.hit_runs += 1;
                r.hit_ms += v.duration_ms.max(0);
            }
        }
        out.push(Window { index: i, full: c.len() == 100, start, end, rows: rows.into_values().collect() });
    }
    for r in dps.runs.iter().filter(|r| !r.hidden && !r.guild_hall) {
        let Some(w) = out.iter_mut().find(|w| r.start >= w.start && r.start < w.end) else { continue };
        let m = r.merged();
        let Some(b) = m.main_boss().filter(|b| b.max_hp > 0) else { continue };
        let Some(me) = b.players.iter().find(|p| p.me) else { continue };
        let row = match w.rows.iter_mut().position(|x| x.dungeon == r.dungeon) {
            Some(k) => &mut w.rows[k],
            None => {
                w.rows.push(WindowRow { dungeon: r.dungeon.clone(), ..Default::default() });
                w.rows.last_mut().expect("just pushed")
            }
        };
        row.dealt += 100.0 * f64::from(me.damage.max(0)) / f64::from(b.max_hp);
        row.fights += 1;
    }
    out
}

/// The dungeon visited most within the account bar's scope and season (a visit's side, seasonal or not, is its
/// character's; one whose character is not known counts only when both sides are shown), and how often.
pub fn most_visited(visits: &DungeonVisits, chars: &Characters, filter: &LootFilter) -> Option<(String, usize)> {
    visit_counts(visits, chars, filter).into_iter().next()
}

/// Every dungeon visited within the account bar's scope and season (as [`most_visited`] counts them), the most
/// visited first (at the same count, by name).
pub fn visit_counts(visits: &DungeonVisits, chars: &Characters, filter: &LootFilter) -> Vec<(String, usize)> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    let shown: Vec<&Visit> = visits.visits.iter().filter(|v| !v.hidden).collect();
    let chained = led_on(&shown);
    for v in shown.iter().zip(chained).filter(|(v, c)| !c && filter.time_ok(v.start)).map(|(v, _)| *v) {
        if let Some(s) = filter.seasonal {
            let side = v.character(chars).and_then(|id| chars.get(id)).map(|c| c.seasonal);
            if side != Some(s) {
                continue;
            }
        }
        *count.entry(v.dungeon.as_str()).or_default() += 1;
    }
    let mut out: Vec<(String, usize)> = count.into_iter().map(|(d, n)| (d.to_string(), n)).collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// The loot dropped within the account bar's scope and season.
#[derive(Debug, Default)]
pub struct Loot {
    /// How often each item dropped.
    pub items: BTreeMap<i32, usize>,
    /// The item that dropped most, and how often.
    pub top: Option<(i32, usize)>,
    /// How many drops of each rarity (by enchantments: common, uncommon, rare, legendary, divine; unknown left out).
    pub rarity: [usize; 5],
}

/// The loot dropped within the account bar's scope and season.
pub fn loot(collection: &Collection, filter: &LootFilter) -> Loot {
    let mut items: BTreeMap<i32, usize> = BTreeMap::new();
    let mut rarity = [0usize; 5];
    for (item, e) in collection.all() {
        for f in e.history.iter().flatten() {
            if f.source != crate::collection::DROP || !filter.matches(f) {
                continue;
            }
            *items.entry(item).or_default() += 1;
            if let Ok(r) = usize::try_from(f.enchants)
                && r < 5
            {
                rarity[r] += 1;
            }
        }
    }
    let top = items.iter().map(|(k, v)| (*k, *v)).max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
    Loot { items, top, rarity }
}

/// One player in [`together`]: their name, their look in the latest run seen with them (class, skin, dyes), and in
/// how many runs they were with any of the others.
#[derive(Debug, Clone, PartialEq)]
pub struct Mate {
    pub name: String,
    pub me: bool,
    pub class_type: i32,
    pub skin: i32,
    pub tex1: i32,
    pub tex2: i32,
    pub runs: u32,
}

/// Who plays with whom in your guild, as far as this app saw it: the players of each run's damage tables that were
/// in your guild (by the guild the run saw them in, or the server's member list), you included. `pairs[i][j]`: in
/// how many runs `mates[i]` and `mates[j]` fought together. At most `most` players, those in the most runs; with
/// more, the rest stacked into one last entry (`others` of them, named after none): its runs and pairs count the runs
/// with any of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Together {
    pub mates: Vec<Mate>,
    pub pairs: Vec<Vec<u32>>,
    pub others: usize,
}

/// The guild's dungeons per day (from the server): each Gobbler user's count for each day, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Daily {
    /// The first day's start (ms).
    pub first: i64,
    pub days: usize,
    /// Each member (the most active first): their name and a count per day.
    pub members: Vec<(String, Vec<u32>)>,
}

/// The server's answer to `/guild/daily`.
pub fn daily_of(j: &lg_world::json::Json) -> Daily {
    use crate::server::{long, text};
    use lg_world::json::Json;
    let days = long(j.get("days")).max(0) as usize;
    let members = match j.get("members") {
        Some(Json::Array(a)) => a
            .iter()
            .map(|m| {
                let mut counts = vec![0u32; days];
                if let Some(Json::Array(c)) = m.get("counts") {
                    for (k, v) in c.iter().enumerate().take(days) {
                        counts[k] = long(Some(v)).max(0) as u32;
                    }
                }
                (text(m.get("ign")), counts)
            })
            .filter(|(n, _)| !n.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    Daily { first: long(j.get("first")), days, members }
}

/// The server's who plays with whom over the whole guild (`me`: your name, lower case).
pub fn together_of(j: &lg_world::json::Json, me: &str) -> Together {
    use crate::server::{long, text};
    use lg_world::json::Json;
    let mates: Vec<Mate> = match j.get("mates") {
        Some(Json::Array(a)) => a
            .iter()
            .map(|m| {
                let name = text(m.get("ign"));
                Mate {
                    me: !name.is_empty() && name.to_lowercase() == me,
                    name,
                    class_type: long(m.get("classType")) as i32,
                    skin: long(m.get("skin")) as i32,
                    tex1: long(m.get("tex1")) as i32,
                    tex2: long(m.get("tex2")) as i32,
                    runs: long(m.get("runs")).max(0) as u32,
                }
            })
            .collect(),
        _ => Vec::new(),
    };
    let n = mates.len();
    let mut pairs = vec![vec![0u32; n]; n];
    if let Some(Json::Array(rows)) = j.get("pairs") {
        for (i, r) in rows.iter().enumerate().take(n) {
            if let Json::Array(cells) = r {
                for (k, c) in cells.iter().enumerate().take(n) {
                    pairs[i][k] = long(Some(c)).max(0) as u32;
                }
            }
        }
    }
    let others = (long(j.get("others")).max(0) as usize).min(n);
    Together { mates, pairs, others }
}

pub fn together(dps: &DpsHistory, guild: &str, members: &std::collections::HashSet<String>, most: usize) -> Together {
    together_weighted(dps, guild, members, most, &|_| 1)
}

/// [`together`] with each run counting as much as `weight` gives its dungeon (instead of once): the players ranked,
/// and `runs` and `pairs` summed, by it.
pub fn together_weighted(
    dps: &DpsHistory,
    guild: &str,
    members: &std::collections::HashSet<String>,
    most: usize,
    weight: &dyn Fn(&str) -> u32,
) -> Together {
    let guild = guild.trim().to_lowercase();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut mates: Vec<Mate> = Vec::new();
    let mut seen: Vec<i64> = Vec::new();
    let mut groups: Vec<(Vec<usize>, u32)> = Vec::new();
    let mut runs: Vec<&crate::dps_history::Run> = dps.runs.iter().filter(|r| !r.hidden && !r.guild_hall).collect();
    runs.sort_by_key(|r| r.start);
    for r in runs {
        let mut here: Vec<usize> = Vec::new();
        for b in &r.bosses {
            for pl in &b.players {
                let key = pl.name.to_lowercase();
                let in_guild = pl.me
                    || (!guild.is_empty() && pl.guild.as_deref().is_some_and(|g| g.trim().to_lowercase() == guild))
                    || members.contains(&key);
                if !in_guild || key.is_empty() {
                    continue;
                }
                let i = *index.entry(key).or_insert_with(|| {
                    mates.push(Mate { name: pl.name.clone(), me: pl.me, class_type: 0, skin: 0, tex1: 0, tex2: 0, runs: 0 });
                    seen.push(0);
                    mates.len() - 1
                });
                // the look of the latest run seen with them
                if r.start >= seen[i] {
                    let m = &mut mates[i];
                    (m.class_type, m.skin, m.tex1, m.tex2) = (pl.class_type, pl.skin, pl.tex1, pl.tex2);
                    m.me |= pl.me;
                    seen[i] = r.start;
                }
                if !here.contains(&i) {
                    here.push(i);
                }
            }
        }
        let w = weight(&r.dungeon);
        if here.len() < 2 || w == 0 {
            continue;
        }
        for &i in &here {
            mates[i].runs += w;
        }
        groups.push((here, w));
    }
    // the players in the most runs together, you always among them when you were with anyone
    let mut order: Vec<usize> = (0..mates.len()).filter(|i| mates[*i].runs > 0).collect();
    order.sort_by(|a, b| {
        mates[*b].me.cmp(&mates[*a].me).then(mates[*b].runs.cmp(&mates[*a].runs)).then(mates[*a].name.cmp(&mates[*b].name))
    });
    let others = order.len().saturating_sub(most);
    order.truncate(most);
    // shown by runs, the most first (you where your runs put you); the rest last
    order.sort_by(|a, b| mates[*b].runs.cmp(&mates[*a].runs).then(mates[*a].name.cmp(&mates[*b].name)));
    let rest = order.len();
    let n = rest + usize::from(others > 0);
    let at: HashMap<usize, usize> = order.iter().enumerate().map(|(x, &i)| (i, x)).collect();
    let mut shown: Vec<Mate> = order.iter().map(|&i| mates[i].clone()).collect();
    if others > 0 {
        shown.push(Mate { name: String::new(), me: false, class_type: 0, skin: 0, tex1: 0, tex2: 0, runs: 0 });
    }
    let mut pairs = vec![vec![0u32; n]; n];
    for (here, w) in &groups {
        // each run once per pair: the rest's entry counts a run with any of them
        let mut at_run: Vec<usize> = here.iter().map(|i| at.get(i).copied().unwrap_or(rest)).collect();
        at_run.sort_unstable();
        at_run.dedup();
        if others > 0 && at_run.contains(&rest) {
            shown[rest].runs += w;
        }
        for (k, &a) in at_run.iter().enumerate() {
            for &b in &at_run[k + 1..] {
                pairs[a][b] += w;
                pairs[b][a] += w;
            }
        }
    }
    Together { mates: shown, pairs, others }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(dungeon: &str, start: i64, done: bool, difficulty: f64) -> Run<'_> {
        Run { chained: false, dungeon, start, done, died: false, duration_ms: 60_000, hits: None, difficulty }
    }

    /// Runs given oldest first, taken newest first as the visits are kept.
    fn bag(visits: &[(&str, i64, bool, f64)]) -> Playbag {
        Playbag::of(visits.iter().rev().map(|(d, s, done, x)| run(d, *s, *done, *x)))
    }

    #[test]
    fn the_whole_guild_from_the_server() {
        let j = lg_world::json::parse(
            r#"{"runs":3,"mates":[{"ign":"Bob","classType":782,"runs":3},{"ign":"Me","runs":2},{"ign":"","runs":1}],"others":2,"pairs":[[0,2,1],[2,0,0],[1,0,0]]}"#,
        )
        .expect("json");
        let t = together_of(&j, "me");
        assert_eq!((t.mates.len(), t.others, t.mates[1].me, t.mates[0].class_type, t.pairs[0][1], t.pairs[2][0]), (3, 2, true, 782, 2, 1));
    }

    #[test]
    fn who_plays_with_whom_in_the_guild() {
        use crate::dps_history::{Boss, DpsHistory, PlayerRow, Run as DpsRun};
        let pl = |name: &str, me: bool, guild: &str| PlayerRow {
            name: name.into(),
            me,
            guild: Some(guild.into()),
            class_type: 782,
            ..Default::default()
        };
        let fight = |players: Vec<PlayerRow>, start: i64| DpsRun {
            dungeon: "Pirate Cave".into(),
            start,
            bosses: vec![Boss { players, ..Default::default() }],
            ..Default::default()
        };
        let mut dps = DpsHistory::default();
        dps.runs = vec![
            fight(vec![pl("Me", true, "G"), pl("Ann", false, "G"), pl("Bob", false, "g"), pl("Stranger", false, "Other")], 1),
            fight(vec![pl("Me", true, "G"), pl("Ann", false, "G")], 2),
            fight(vec![pl("Me", true, "G"), pl("Cid", false, "")], 3),
            fight(vec![pl("Me", true, "G")], 4),
        ];
        let members: std::collections::HashSet<String> = ["cid".to_string()].into();
        let t = together(&dps, "G", &members, 10);
        let names: Vec<&str> = t.mates.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Me", "Ann", "Bob", "Cid"]);
        assert_eq!(t.mates[0].runs, 3);
        assert_eq!((t.pairs[0][1], t.pairs[1][0], t.pairs[1][2], t.pairs[0][3], t.pairs[2][3]), (2, 2, 1, 1, 0));
        // at most 2: the rest stacked (Bob and Cid), a run counted once however many of them were in it
        let t = together(&dps, "G", &members, 2);
        assert_eq!(t.mates.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Me", "Ann", ""]);
        assert_eq!((t.others, t.mates[2].runs), (2, 2));
        assert_eq!((t.pairs[0][2], t.pairs[1][2], t.pairs[2][2]), (2, 1, 0));
    }

    #[test]
    fn averages_the_latest_completed_dungeons() {
        let p =
            bag(&[("Pirate Cave", 1, true, 1.0), ("The Shatters", 2, false, 10.0), ("Lost Halls", 3, true, 8.0), ("Vault", 4, true, 0.0)]);
        // a run not completed and a place without a difficulty do not count
        assert_eq!(p.average(), Some(4.5));
        assert_eq!(p.peak(), Some(8.0));
        assert!(p.completed("lost halls") && !p.completed("The Shatters"));
        assert_eq!(p.dungeons["The Shatters"].runs, 1);
        assert_eq!(Playbag::default().average(), None);
        // only the latest 100
        let many: Vec<(&str, i64, bool, f64)> =
            (0..150).map(|i| if i < 50 { ("Pirate Cave", i, true, 1.0) } else { ("Lost Halls", i, true, 8.0) }).collect();
        assert_eq!(bag(&many).average(), Some(8.0));
        // a point for each whole hundred, oldest first: the first hundred half easy, half hard
        let (open, f) = bag(&many).forecast().unwrap();
        // the 50 under way against the hundred before (4.5): all pulled up by Lost Halls
        assert_eq!((open, f.average, f.up.clone(), f.down), (50, 8.0, Some(Mover { dungeon: "Lost Halls".to_string(), runs: 50 }), None));
        assert_eq!(bag(&many[..100]).forecast(), None);
        let blocks = bag(&many).blocks;
        // the first hundred against its own average: Lost Halls above, Pirate Cave below
        let first = Block {
            start: 0,
            end: 99,
            average: 4.5,
            up: Some(Mover { dungeon: "Lost Halls".to_string(), runs: 50 }),
            down: Some(Mover { dungeon: "Pirate Cave".to_string(), runs: 50 }),
        };
        assert_eq!(blocks, vec![first]);
        let more: Vec<(&str, i64, bool, f64)> = (0..250).map(|i| ("Lost Halls", i, true, 8.0)).collect();
        assert_eq!(bag(&more).blocks.len(), 2);
        assert!(bag(&many[..99]).blocks.is_empty());
    }

    #[test]
    fn keeps_what_was_completed_and_follows_its_own_visits() {
        let mut p = bag(&[("Pirate Cave", 10, true, 1.0), ("Lost Halls", 20, true, 8.0)]);
        // the visits change (one removed): the latest follow them, the dungeon once completed stays
        assert!(p.take(bag(&[("Pirate Cave", 10, true, 1.0)]), true));
        assert_eq!(p.recent.len(), 1);
        assert!(p.completed("Lost Halls"));
        // another PC's older clears fill in, newer ones it has are not taken over ours
        let theirs = bag(&[("Snake Pit", 5, true, 2.5), ("Spider Den", 30, true, 1.5)]);
        assert!(p.merge_sync(&json::parse(&theirs.json()).unwrap()));
        assert_eq!(p.recent.iter().map(|c| c.start).collect::<Vec<_>>(), vec![10, 5]);
        assert!(p.completed("Spider Den") && p.dirty);
        // the same again changes nothing
        assert!(!p.merge_sync(&json::parse(&theirs.json()).unwrap()));
        // a document from before the Oryx chain rule: only what was completed comes over
        let old = theirs.json().replace("\"version\":4", "\"version\":2");
        let back = Playbag::from_json(&json::parse(&old).unwrap());
        assert!(back.recent.is_empty() && back.completed("Spider Den") && back.dungeons["Spider Den"].runs == 0);
    }

    #[test]
    fn drops_shatters_clears_from_before_the_shatters_rule() {
        let theirs = bag(&[("The Shatters", 5, true, 10.0), ("Spider Den", 30, true, 1.5)]);
        let old = theirs.json().replace("\"version\":4", "\"version\":3");
        let back = Playbag::from_json(&json::parse(&old).unwrap());
        assert!(!back.completed("The Shatters") && back.completed("Spider Den"));
        assert!(back.recent.iter().all(|c| c.dungeon != "The Shatters"));
        // a document of this version keeps them
        let now = Playbag::from_json(&json::parse(&theirs.json()).unwrap());
        assert!(now.completed("The Shatters"));
    }

    #[test]
    fn reads_what_it_writes() {
        let mut p = Playbag::of(
            [
                Run { died: true, hits: Some((7, 900)), ..run("Oryx's Castle", 10, false, 4.5) },
                run("Oryx's Castle", 8, true, 4.5),
                run("Pirate Cave", 3, false, 1.0),
            ]
            .into_iter(),
        );
        p.classes.insert("Wizard".into(), 5000);
        p.potential = 12_345;
        p.potential_class = "Wizard".into();
        p.blocks =
            vec![Block { start: 1, end: 9, average: 6.25, up: Some(Mover { dungeon: "Lost Halls".to_string(), runs: 4 }), down: None }];
        let back = Playbag::from_json(&json::parse(&p.json()).unwrap());
        assert_eq!((back.dungeons, back.recent, back.classes, back.blocks), (p.dungeons, p.recent, p.classes, p.blocks));
        assert_eq!((back.potential, back.potential_class.as_str()), (12_345, "Wizard"));
    }

    #[test]
    fn each_dungeon_keeps_its_last_50_runs() {
        // 60 runs, newest first: the 10 oldest died
        let runs: Vec<Run> = (0..60)
            .map(|i| Run { died: i >= 50, hits: (i % 2 == 0).then_some((4, 400)), ..run("Lost Halls", 100 - i, i < 50, 8.0) })
            .collect();
        let p = Playbag::of(runs.into_iter());
        let d = &p.dungeons["Lost Halls"];
        assert_eq!((d.runs, d.clears, d.deaths), (60, 50, 10));
        assert_eq!((d.last.runs, d.last.clears, d.last.deaths, d.last.hit_runs), (50, 50, 0, 25));
        assert_eq!((d.last.avg_hits(), d.last.avg_damage(), d.last.avg_time_ms()), (Some(4.0), Some(400.0), Some(60_000)));
        assert_eq!(p.death_dungeon(), Some(("Lost Halls", 10)));
    }

    #[test]
    fn an_oryx_run_counts_as_the_part_left_from() {
        let visit = |d: &str, start: i64| {
            let mut v = Visit::new(d, start);
            v.duration_ms = 120_000;
            v
        };
        // newest first: Castle -> Chamber -> Wine Cellar in one go, then later a Castle alone, then a Chamber a
        // day later (not the same run)
        let vs = [
            visit("Oryx's Chamber", 90_000_000),
            visit("Oryx's Castle", 1_000_000),
            visit("Wine Cellar", 261_000),
            visit("Oryx's Chamber", 131_000),
            visit("Oryx's Castle", 1_000),
        ];
        let refs: Vec<&Visit> = vs.iter().collect();
        assert_eq!(led_on(&refs), vec![false, false, false, true, true]);
        let p = Playbag::of(refs.iter().zip(led_on(&refs)).map(|(v, chained)| Run { chained, ..run(&v.dungeon, v.start, true, 4.5) }));
        // the first Castle and Chamber are completed but not runs of their own
        assert_eq!(p.dungeons["Oryx's Castle"].runs, 1);
        assert_eq!(p.dungeons["Oryx's Chamber"].runs, 1);
        assert_eq!(p.dungeons["Wine Cellar"].runs, 1);
        assert_eq!(p.recent.len(), 3);
        assert!(p.completed("Oryx's Chamber") && p.completed("Wine Cellar"));
        // a Castle gone on from, with no Castle run alone: completed, yet no run
        let p = Playbag::of(
            refs[2..].iter().zip(led_on(&refs[2..])).map(|(v, chained)| Run { chained, ..run(&v.dungeon, v.start, true, 4.5) }),
        );
        assert_eq!((p.dungeons["Oryx's Castle"].runs, p.completed("Oryx's Castle")), (0, true));
        assert_eq!(p.top_dungeons(10), vec![("Wine Cellar", 1)]);
    }

    #[test]
    fn finds_the_best_and_the_hardest() {
        let mut runs = Vec::new();
        for i in 0..4 {
            runs.push(Run { hits: Some((2, 100)), ..run("Pirate Cave", i, true, 1.0) });
            runs.push(Run { hits: Some((9, 900)), ..run("Lost Halls", i, true, 8.0) });
            runs.push(Run { hits: Some((5, 300)), ..run("The Void", i, true, 8.5) });
        }
        runs.push(run("The Shatters", 9, false, 10.0));
        let p = Playbag::of(runs.into_iter());
        let diff: HashMap<String, f64> =
            [("Pirate Cave", 1.0), ("Lost Halls", 8.0), ("The Void", 8.5), ("The Shatters", 10.0)].map(|(k, v)| (k.to_string(), v)).into();
        // the average is about 5.8: Pirate Cave is below the player's level
        assert_eq!(p.best_dungeon(&diff), Some(("The Void", 5.0)));
        // only what was entered and never completed: the Sanctuary, never entered, is not one
        assert_eq!(p.hardest_not_completed(&diff, 5), vec![("The Shatters", 10.0, 1)]);
        // hardest first; the not completed Shatters has no damage known and comes after at its difficulty
        let order: Vec<&str> = p.by_difficulty(&diff).iter().map(|x| x.0).collect();
        assert_eq!(order, vec!["The Shatters", "The Void", "Lost Halls", "Pirate Cave"]);
        assert_eq!(p.top_dungeons(1), vec![("Lost Halls", 4)]);
    }
}
