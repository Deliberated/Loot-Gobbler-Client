//! The season's missions (Java: `Missions`): what each asks and rewards (`missions/getClientSeasons`, JSON) and your
//! progress and claims (`missions/getPlayerMissions`), from the game's web API; progress steps the game connection
//! sends (packet 165) are added on top until the next fetch.
//!
//! The UI's views of them come with the UI.

use crate::gson;
use crate::java::{self, Thrown};
use lg_world::json::{self, Json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cond {
    pub kind: i32,
    pub target: Option<Json>,
    pub amount: i32,
    pub time: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reward {
    pub kind: i32,
    pub target: Option<Json>,
    pub amount: i64,
}

impl Cond {
    /// Java `target`: the target as text.
    pub fn target_text(&self) -> String {
        match &self.target {
            None | Some(Json::Null) => String::new(),
            Some(t) => t.as_string().unwrap_or_else(|_| t.write()),
        }
    }

    /// Java `Cond.text`: what it asks, as a sentence ("Complete 3 Ocean Trench").
    pub fn text(&self) -> String {
        let n = if self.amount > 0 { format!("{} ", self.amount) } else { String::new() };
        let t = nice(&self.target_text());
        match self.kind {
            1 => format!("Defeat {n}{t}"),
            2 => format!("Defeat {n}enemies"),
            3 => format!("Complete {n}{t}"),
            4 => format!("Complete {n}dungeons of difficulty {t}"),
            7 => format!("Close {n}realms"),
            12 => format!("Complete {n}{} of difficulty {t}", if self.amount == 1 { "dungeon" } else { "dungeons" }),
            14 => format!("Complete {n}{t}{}", self.time.map_or(String::new(), |s| format!(" in under {}", clock(s)))),
            15 => format!("Gain {} EXP", crate::guild::grouped(i64::from(self.amount))),
            _ if t.is_empty() => "Objective".into(),
            _ => format!("Complete {n}{t}"),
        }
    }
}

/// Java `nice`: "BOSS_OCEAN_TRENCH" -> "Ocean Trench" (anything else as it is).
pub fn nice(target: &str) -> String {
    let t = target.trim();
    let t = t.strip_prefix("BOSS_").unwrap_or(t);
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        return t.to_string();
    }
    t.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_string() + &c.as_str().to_lowercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn clock(seconds: i32) -> String {
    if seconds >= 60 { format!("{}:{:02} min", seconds / 60, seconds % 60) } else { format!("{seconds} s") }
}

impl Reward {
    /// Java `itemId`.
    pub fn item_id(&self) -> i32 {
        match &self.target {
            None | Some(Json::Null) => 0,
            Some(t) => t.as_string().ok().and_then(|s| java::parse_int(java::trim(&s)).ok()).unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mission {
    pub id: i32,
    pub name: Option<String>,
    pub desc: Option<String>,
    pub conds: Vec<Option<Cond>>,
    pub cond_spread: Option<String>,
    pub rewards: Vec<Option<Reward>>,
    pub rewards_spread: Option<String>,
    pub worn_restriction: Option<Json>,
    pub parents_str: Option<String>,
    pub icon: Option<String>,
    pub interval: f64,
    pub participants: i32,
}

impl Default for Mission {
    fn default() -> Self {
        Mission {
            id: 0,
            name: Some(String::new()),
            desc: Some(String::new()),
            conds: Vec::new(),
            cond_spread: None,
            rewards: Vec::new(),
            rewards_spread: None,
            worn_restriction: None,
            parents_str: Some(String::new()),
            icon: Some(String::new()),
            interval: 0.0,
            participants: 0,
        }
    }
}

impl Mission {
    /// Java `groups`: the objectives grouped (within a group any one is enough).
    pub fn groups(&self) -> Vec<Vec<usize>> {
        match &self.cond_spread {
            Some(s) if s.encode_utf16().count() == self.conds.len() => {
                let mut by: Vec<(u16, Vec<usize>)> = Vec::new();
                for (i, c) in s.encode_utf16().enumerate() {
                    match by.iter_mut().find(|(k, _)| *k == c) {
                        Some((_, v)) => v.push(i),
                        None => by.push((c, vec![i])),
                    }
                }
                by.into_iter().map(|(_, v)| v).collect()
            }
            _ => (0..self.conds.len()).map(|i| vec![i]).collect(),
        }
    }

    /// Java `repeatable`.
    pub fn repeatable(&self) -> bool {
        self.interval > 0.0 || self.name.as_deref().is_some_and(|n| n.contains("Repeatable"))
    }

    /// Java `parents`: the missions it comes after.
    pub fn parents(&self) -> Vec<i32> {
        self.parents_str.as_deref().unwrap_or("").split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect()
    }

    /// Java `worn`: what must be equipped for it ("Ring"...).
    pub fn worn(&self) -> Vec<String> {
        let Some(Json::Array(a)) = &self.worn_restriction else { return Vec::new() };
        a.iter()
            .filter_map(|e| {
                let text = |k: &str| e.get(k).filter(|v| !matches!(v, Json::Null)).and_then(|v| v.as_string().ok());
                text("display").or_else(|| text("type").map(|t| nice(&t))).filter(|s| !s.trim().is_empty())
            })
            .collect()
    }

    /// Java `MissionsView.forYou`: why this character makes no progress on it ("Needs a seasonal character"), or
    /// None if it does. `slot_names`: the class's slot names (Weapon types, "Ring"...).
    pub fn for_you(&self, seasonal: bool, crucible: bool, slot_names: &[String]) -> Option<String> {
        let p = self.participants;
        let allowed = p == 0 || p == 255 || (p & 2 != 0 && seasonal) || (p & 4 != 0 && crucible) || (p & 1 != 0 && !seasonal);
        if !allowed {
            return Some(
                if p & 4 != 0 && p & 2 == 0 {
                    "Needs a crucible character"
                } else if p & 2 != 0 {
                    "Needs a seasonal character"
                } else {
                    "Not for this character"
                }
                .into(),
            );
        }
        if !slot_names.is_empty() {
            for w in self.worn() {
                if !slot_names.iter().any(|s| s.eq_ignore_ascii_case(&w)) {
                    return Some(format!("Needs a class with a {w}"));
                }
            }
        }
        None
    }

    /// Java `complete`: progress meets every group (a null objective throws).
    pub fn complete(&self, progress: &[i32]) -> Result<bool, Thrown> {
        let groups = self.groups();
        if groups.is_empty() {
            return Ok(false);
        }
        for g in groups {
            let mut any = false;
            for i in g {
                if i < progress.len() && progress[i] >= self.conds[i].as_ref().ok_or(Thrown)?.amount {
                    any = true;
                }
            }
            if !any {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Java `rewardGroups`: the item rewards per group (one of each group is given).
    pub fn reward_groups(&self) -> Vec<Vec<&Option<Reward>>> {
        match &self.rewards_spread {
            Some(s) if s.encode_utf16().count() == self.rewards.len() => {
                let mut by: Vec<(u16, Vec<&Option<Reward>>)> = Vec::new();
                for (i, c) in s.encode_utf16().enumerate() {
                    match by.iter_mut().find(|(k, _)| *k == c) {
                        Some((_, v)) => v.push(&self.rewards[i]),
                        None => by.push((c, vec![&self.rewards[i]])),
                    }
                }
                by.into_iter().map(|(_, v)| v).collect()
            }
            _ => self.rewards.iter().map(|r| vec![r]).collect(),
        }
    }
}

/// Java's `String.hashCode`, as `season-art` names its files.
fn java_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// The folder the battle passes' pictures are kept in (in the app's folder).
pub const ART_DIR: &str = "season-art";

impl Season {
    /// Its picture: where the game keeps it, and the file it is kept as in `season-art` ("55-4857da2e.jpg", as the
    /// Java app names them).
    pub fn art(&self) -> Option<(String, String)> {
        let url = self.game_data.as_ref()?.get("backgroundSprite")?.as_string().ok().filter(|u| u.starts_with("https://"))?;
        let ext = if url.to_lowercase().ends_with(".png") { "png" } else { "jpg" };
        let name = format!("{}-{:x}.{ext}", self.id, java_hash(&url) as u32);
        Some((url, name))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Season {
    pub id: i32,
    pub name: Option<String>,
    pub current: i32,
    pub available: i32,
    pub end_date: i64,
    pub missions: Vec<Option<Mission>>,
    pub game_data: Option<Json>,
}

/// Where a mission stands for you (Java `Missions.Status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Claimable,
    InProgress,
    Cooldown,
    Claimed,
    Locked,
}

/// One mission as shown (Java `Missions.View`): its season and definition, your progress, where it stands, and
/// when it opens again (on cooldown, unix seconds).
#[derive(Debug, Clone)]
pub struct View<'a> {
    pub season: &'a Season,
    pub mission: &'a Mission,
    pub progress: Vec<i32>,
    pub status: Status,
    pub resets_at: i64,
}

/// Your state of one mission.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prog {
    pub progress: Vec<i32>,
    /// 0 working on it, 1 done (to claim), 2/3 claimed.
    pub state: i32,
    pub claimed_at: i64,
    pub claims: i32,
    pub ever_done: bool,
}

#[derive(Debug, Default)]
pub struct Missions {
    pub defs: Option<Vec<Season>>,
    /// By "season:mission", in the order put (Java's `HashMap`: nothing walks it in order).
    pub progs: BTreeMap<String, Prog>,
    pub locked: BTreeSet<String>,
    pub unlocked: BTreeSet<String>,
    pub token: Option<String>,
    pub asked: i64,
    /// A mission was claimed: fetch the missions again at this time (Java waits 3 s), 0 = not.
    pub refetch_at: i64,
    pub fetched: i64,
    pub problem: Option<String>,
    pub fetching: bool,
    /// What Java's missions-seasons.json and missions-player.xml hold: the last answers read.
    pub seasons_file: Option<String>,
    pub player_file: Option<String>,
    /// Java would write its file now (its `save()`): the app writes it.
    pub dirty: bool,
}

fn json_field<'a>(o: &'a Json, k: &str) -> Option<&'a Json> {
    o.get(k)
}

fn object(v: &Json) -> Result<&Json, Thrown> {
    match v {
        Json::Object(_) => Ok(v),
        _ => Err(Thrown), // Gson: expected BEGIN_OBJECT
    }
}

fn cond(v: &Json) -> Result<Cond, Thrown> {
    let o = object(v)?;
    let mut c = Cond::default();
    if let Some(x) = gson::int(json_field(o, "type"))? {
        c.kind = x;
    }
    if let Some(t) = json_field(o, "target") {
        c.target = Some(t.clone());
    }
    if let Some(x) = gson::int(json_field(o, "amount"))? {
        c.amount = x;
    }
    // Integer: null stays null
    c.time = gson::int(json_field(o, "time"))?;
    Ok(c)
}

fn reward(v: &Json) -> Result<Reward, Thrown> {
    let o = object(v)?;
    let mut r = Reward::default();
    if let Some(x) = gson::int(json_field(o, "type"))? {
        r.kind = x;
    }
    if let Some(t) = json_field(o, "target") {
        r.target = Some(t.clone());
    }
    if let Some(x) = gson::long(json_field(o, "amount"))? {
        r.amount = x;
    }
    Ok(r)
}

fn mission(v: &Json) -> Result<Mission, Thrown> {
    let o = object(v)?;
    let mut m = Mission::default();
    let s = |k: &str| gson::string(json_field(o, k));
    if let Some(x) = gson::int(json_field(o, "id"))? {
        m.id = x;
    }
    if let Some(x) = s("name")? {
        m.name = x;
    }
    if let Some(x) = s("desc")? {
        m.desc = x;
    }
    // null lists become empty in parseDefs
    m.conds = gson::list(json_field(o, "conds"), cond)?.flatten().unwrap_or_default();
    if let Some(x) = s("condSpread")? {
        m.cond_spread = x;
    }
    m.rewards = gson::list(json_field(o, "rewards"), reward)?.flatten().unwrap_or_default();
    if let Some(x) = s("rewardsSpread")? {
        m.rewards_spread = x;
    }
    if let Some(w) = json_field(o, "wornRestriction") {
        m.worn_restriction = Some(w.clone());
    }
    if let Some(x) = s("parentsStr")? {
        m.parents_str = x;
    }
    if let Some(x) = s("icon")? {
        m.icon = x;
    }
    if let Some(x) = gson::double(json_field(o, "interval"))? {
        m.interval = x;
    }
    if let Some(x) = gson::int(json_field(o, "participants"))? {
        m.participants = x;
    }
    Ok(m)
}

fn season(v: &Json) -> Result<Season, Thrown> {
    let o = object(v)?;
    let mut s = Season { id: 0, name: Some(String::new()), current: 0, available: 0, end_date: 0, missions: Vec::new(), game_data: None };
    if let Some(x) = gson::int(json_field(o, "id"))? {
        s.id = x;
    }
    if let Some(x) = gson::string(json_field(o, "name"))? {
        s.name = x;
    }
    if let Some(x) = gson::int(json_field(o, "current"))? {
        s.current = x;
    }
    if let Some(x) = gson::int(json_field(o, "available"))? {
        s.available = x;
    }
    if let Some(x) = gson::long(json_field(o, "endDate"))? {
        s.end_date = x;
    }
    s.missions = gson::list(json_field(o, "missions"), mission)?.flatten().unwrap_or_default();
    match json_field(o, "gameData") {
        None => {}
        Some(g @ Json::Object(_)) => s.game_data = Some(g.clone()),
        Some(_) => return Err(Thrown), // a JsonObject field: anything else (null too) throws
    }
    Ok(s)
}

/// Java `parseDefs`: `Err` where Gson (or the null checks after it) throws.
pub fn parse_defs(text: &str) -> Result<Vec<Season>, Thrown> {
    if java::is_blank(text) {
        return Ok(Vec::new()); // fromJson of nothing is null: new Seasons()
    }
    let root = json::parse(text).map_err(|_| Thrown)?;
    if root == Json::Null {
        return Ok(Vec::new());
    }
    let o = object(&root)?;
    let seasons = gson::list(o.get("seasons"), season)?.flatten().unwrap_or_default();
    // parseDefs walks every season and mission: a null one throws
    let mut out = Vec::new();
    for s in seasons {
        let s = s.ok_or(Thrown)?;
        for m in &s.missions {
            m.as_ref().ok_or(Thrown)?;
        }
        out.push(s);
    }
    Ok(out)
}

/// Java `ints`: "a:b:c", a part not a number is 0.
fn ints(s: &str) -> Vec<i32> {
    java::split(java::trim(s), ':').into_iter().map(|p| java::parse_int(java::trim(p)).unwrap_or(0)).collect()
}

/// Java `tag`: the text inside `<name...>...</name>`.
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = xml.find(&format!("<{name}"))?;
    let start = open + xml[open..].find('>')?;
    if start > 0 && xml.as_bytes()[start - 1] == b'/' {
        return None;
    }
    let end = start + xml[start..].find(&format!("</{name}>"))?;
    Some(&xml[start + 1..end])
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn pairs(section: Option<&str>, into: &mut BTreeSet<String>) {
    let Some(section) = section else { return };
    for e in java::split(section, ';') {
        let f = java::split(java::trim(e), ',');
        if f.len() == 2 && digits(java::trim(f[0])) && digits(java::trim(f[1])) {
            into.insert(format!("{}:{}", java::trim(f[0]), java::trim(f[1])));
        }
    }
}

/// `<Season\s[^>]*id="(\d+)"[^>]*>(.*?)</Season>` (dot matching newlines): every (id, body).
fn season_blocks(xml: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = xml[from..].find("<Season") {
        let at = from + i;
        let after = at + "<Season".len();
        let ws = xml[after..].chars().next().is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r'));
        let gt = xml[after..].find('>').map(|g| after + g);
        if ws && let Some(gt) = gt {
            // greedy [^>]*: the last id="digits" before the '>' (after the whitespace)
            let tag = &xml[after + 1..gt];
            let mut best = None;
            let mut k = 0;
            while let Some(j) = tag[k..].find("id=\"") {
                let v = k + j + 4;
                let n = tag.as_bytes()[v..].iter().take_while(|b| b.is_ascii_digit()).count();
                if n > 0 && tag.as_bytes().get(v + n) == Some(&b'"') {
                    best = Some(&tag[v..v + n]);
                }
                k = k + j + 1;
            }
            if let (Some(id), Some(end)) = (best, xml[gt + 1..].find("</Season>")) {
                out.push((id, &xml[gt + 1..gt + 1 + end]));
                from = gt + 1 + end + "</Season>".len();
                continue;
            }
        }
        from = at + 1;
    }
    out
}

impl Missions {
    /// What the Java app kept (its last answers, `missions-seasons.json` and `missions-player.xml`), read only; the
    /// player file's time is when they were fetched. Java stops at what it cannot read.
    pub fn import(dir: &std::path::Path) -> Missions {
        let mut m = Missions::default();
        let (seasons, player) = (dir.join("missions-seasons.json"), dir.join("missions-player.xml"));
        if let Ok(text) = std::fs::read_to_string(&seasons) {
            match parse_defs(&text) {
                Ok(d) => m.defs = Some(d),
                Err(_) => return m,
            }
            m.seasons_file = Some(text);
        }
        if let Ok(text) = std::fs::read_to_string(&player) {
            if m.apply_player(&text).is_err() {
                return m;
            }
            m.fetched = crate::tinkerer::modified_ms(&player).unwrap_or(0);
            m.player_file = Some(text);
        }
        m
    }

    /// Java `applyPlayer`: your progress per tree ("mission,a:b:c,state,updated,claims,claimedAt|...") and the lock
    /// lists. `Err` where Java throws (a tree id past an int).
    pub fn apply_player(&mut self, xml: &str) -> Result<(), Thrown> {
        self.locked.clear();
        self.unlocked.clear();
        pairs(tag(xml, "LockedMissions"), &mut self.locked);
        pairs(tag(xml, "UnlockedMissions"), &mut self.unlocked);
        for (tree, body) in season_blocks(xml) {
            let tree = java::parse_int(tree)?;
            for entry in java::split(body, '|') {
                let f = java::split(java::trim(entry), ',');
                if f.len() < 3 {
                    continue;
                }
                let read = || -> Result<(i32, Prog), Thrown> {
                    let mut p = Prog::default();
                    let id = java::parse_int(java::trim(f[0]))?;
                    p.progress = ints(f[1]);
                    p.state = java::parse_int(java::trim(f[2]))?;
                    if f.len() > 4 {
                        p.claims = java::parse_int(java::trim(f[4]))?.max(0);
                    }
                    if f.len() > 5 {
                        p.claimed_at = java::parse_long(java::trim(f[5]))?.max(0);
                    }
                    p.ever_done = p.state >= 2 || p.claims > 0 || p.claimed_at > 0;
                    Ok((id, p))
                };
                if let Ok((id, p)) = read() {
                    self.progs.insert(format!("{tree}:{id}"), p);
                }
            }
        }
        Ok(())
    }

    /// The fetch's answers (Java: the end of `fetch`'s thread): both there and no error: read; else the problem.
    pub fn answered(&mut self, seasons: Option<String>, player: Option<String>, now: i64) {
        let (Some(s), Some(p)) = (seasons, player) else {
            self.problem = Some("no answer".into());
            return;
        };
        if s.contains("<Error") || p.contains("<Error") {
            let why = java::trim(if s.contains("<Error") { &s } else { &p }).to_string();
            self.problem = Some(why.chars().take(200).collect());
            return;
        }
        let Ok(parsed) = parse_defs(&s) else {
            self.problem = Some("missions not readable".into());
            return;
        };
        self.defs = Some(parsed);
        self.progs.clear();
        if self.apply_player(&p).is_err() {
            self.problem = Some("missions not readable".into());
            return;
        }
        self.seasons_file = Some(s);
        self.player_file = Some(p);
        self.dirty = true;
        self.fetched = now;
        self.problem = None;
    }

    /// The missions nobody has made progress on (all at 0, not done, not locked) in the seasons still running at
    /// `now_s` (seconds): what a game mode run could still do alone from the start. Key ("season:mission") and the
    /// mission, by season and the season's order.
    pub fn untouched(&self, now_s: i64) -> Vec<(String, &Mission)> {
        let mut out = Vec::new();
        for season in self.defs.iter().flatten() {
            if season.end_date > 0 && season.end_date < now_s {
                continue;
            }
            for m in season.missions.iter().flatten() {
                let key = format!("{}:{}", season.id, m.id);
                if self.locked.contains(&key) {
                    continue;
                }
                let fresh = self.progs.get(&key).is_none_or(|p| p.state == 0 && p.progress.iter().all(|v| *v == 0));
                if fresh {
                    out.push((key, m));
                }
            }
        }
        out
    }

    /// A mission by its key ("season:mission").
    pub fn by_key(&self, key: &str) -> Option<&Mission> {
        let (s, m) = key.split_once(':')?;
        self.def(s.parse().ok()?, m.parse().ok()?)
    }

    /// Java `views`: per season (the current first, those neither current nor available left out) every mission
    /// with where it stands at `now_s` (unix seconds).
    pub fn views(&self, now_s: i64) -> Vec<(&Season, Vec<View<'_>>)> {
        let Some(defs) = &self.defs else { return Vec::new() };
        let mut seasons: Vec<&Season> = defs.iter().filter(|s| !(s.available == 0 && s.current == 0)).collect();
        seasons.sort_by_key(|s| std::cmp::Reverse(s.current));
        seasons.into_iter().map(|s| (s, s.missions.iter().flatten().map(|m| self.view(s, m, now_s)).collect())).collect()
    }

    fn view<'a>(&self, s: &'a Season, m: &'a Mission, now: i64) -> View<'a> {
        let key = format!("{}:{}", s.id, m.id);
        let p = self.progs.get(&key);
        let mut progress = p.map_or(vec![0; m.conds.len()], |p| p.progress.clone());
        if progress.len() < m.conds.len() {
            progress.resize(m.conds.len(), 0);
        }
        let mk = |progress: Vec<i32>, status: Status, resets_at: i64| View { season: s, mission: m, progress, status, resets_at };
        if let Some(p) = p
            && p.state >= 2
        {
            if m.repeatable() && p.claimed_at > 0 {
                let resets = p.claimed_at + (m.interval * 86_400.0).round() as i64;
                if resets > now {
                    return mk(progress, Status::Cooldown, resets);
                }
                // the cooldown is over: open again, from nothing (the claim's progress is gone)
                return mk(vec![0; m.conds.len()], Status::InProgress, 0);
            }
            return mk(progress, Status::Claimed, 0);
        }
        let started = p.is_some_and(|p| p.state >= 1 || p.progress.iter().any(|v| *v > 0));
        let engaged = started || p.is_some_and(|p| p.ever_done);
        // two paths into a mission: either one opens it
        let parents = m.parents();
        let parents_done = parents.is_empty()
            || parents.iter().any(|parent| self.progs.get(&format!("{}:{parent}", s.id)).is_some_and(|p| p.ever_done || p.state >= 2));
        let open = parents_done || self.unlocked.contains(&key) || engaged;
        if (self.locked.contains(&key) && !engaged) || !open {
            return mk(progress, Status::Locked, 0);
        }
        if p.is_some_and(|p| p.state == 1) || m.complete(&progress).unwrap_or(false) {
            return mk(progress, Status::Claimable, 0);
        }
        mk(progress, Status::InProgress, 0)
    }

    /// A season's mission by its id (Java `mission`).
    fn def(&self, season: i32, id: i32) -> Option<&Mission> {
        self.defs.as_ref()?.iter().find(|s| s.id == season)?.missions.iter().flatten().find(|m| m.id == id)
    }

    /// Finished and not claimed yet (Java `ready`).
    fn ready(&self, season: i32, m: &Mission) -> bool {
        self.progs
            .get(&format!("{season}:{}", m.id))
            .is_some_and(|p| p.state == 1 || (p.state == 0 && m.complete(&p.progress).unwrap_or(false)))
    }

    /// Java `progressPacket`: progress steps from the game connection (packet 165), "prog/season,mission,a:b:c|..."
    /// after an optional "pool/#"; the numbers are added to what you had. Ignored until the missions are known.
    /// Gives the missions stepped on, those begun at 0 with this step and the others ("season:mission").
    pub fn progress_packet(&mut self, s: &str) -> (Vec<String>, Vec<String>) {
        let (mut started, mut going) = (Vec::new(), Vec::new());
        let s = s.trim();
        let s = s.strip_prefix("pool/#").unwrap_or(s);
        let Some(entries) = s.strip_prefix("prog/") else { return (started, going) };
        if self.defs.is_none() {
            return (started, going);
        }
        for entry in entries.split('|') {
            let f: Vec<&str> = entry.trim().split(',').collect();
            if f.len() < 3 {
                continue;
            }
            let (Ok(season), Ok(id)) = (f[0].trim().parse::<i32>(), f[1].trim().parse::<i32>()) else { continue };
            if self.def(season, id).is_none() {
                continue;
            }
            let Ok(step) = f[2].split(':').map(|x| x.trim().parse::<i32>()).collect::<Result<Vec<i32>, _>>() else { continue };
            let key = format!("{season}:{id}");
            let p = self.progs.entry(key.clone()).or_default();
            let was_zero = p.progress.iter().all(|v| *v == 0);
            if p.progress.len() < step.len() {
                p.progress.resize(step.len(), 0);
            }
            let mut any = false;
            for (i, v) in step.iter().enumerate() {
                if *v != 0 {
                    p.progress[i] += v;
                    any = true;
                }
            }
            if any {
                if was_zero { started.push(key) } else { going.push(key) }
            }
        }
        (started, going)
    }

    /// Java `claimedMission`: which mission a claim (packet 163: the season and the mission's place on its board) is
    /// about, with its item rewards per group (one of each group is given). The place is the mission's position in
    /// the season's list; if that one is not finished, the season's only finished, unclaimed mission is taken.
    pub fn claimed_mission(&self, season_id: i32, position: i32) -> (Option<String>, Vec<Vec<i32>>) {
        let season = self.defs.as_ref().and_then(|d| d.iter().find(|s| s.id == season_id));
        let mut m = None;
        if let Some(season) = season {
            let at = usize::try_from(position).ok().and_then(|i| season.missions.get(i)).and_then(Option::as_ref);
            m = at.filter(|x| self.ready(season_id, x));
            if m.is_none() {
                let ready: Vec<&Mission> = season.missions.iter().flatten().filter(|x| self.ready(season_id, x)).collect();
                if ready.len() == 1 {
                    m = Some(ready[0]);
                }
            }
        }
        let mut rewards = Vec::new();
        let key = m.map(|m| {
            for g in m.reward_groups() {
                let items: Vec<i32> =
                    g.iter().flat_map(|r| r.as_ref()).filter(|r| r.kind == 2).map(Reward::item_id).filter(|id| *id > 0).collect();
                if !items.is_empty() {
                    rewards.push(items);
                }
            }
            format!("{season_id}:{}", m.id)
        });
        crate::applog::line(
            "game",
            &format!(
                "Mission claimed: season {season_id}, place {position} -> {}",
                m.map_or("not known".to_string(), |m| format!("{} ({})", m.name.as_deref().unwrap_or("?"), key.as_deref().unwrap_or("")))
            ),
        );
        (key, rewards)
    }

    pub fn dump(&self) -> String {
        let q = |s: &Option<String>| s.as_deref().map_or("null".into(), |s| lg_protocol::dump::to_string(&s.to_string()));
        let mut out = format!(
            "missions-state fetched={} problem={} locked=[{}] unlocked=[{}]\n",
            self.fetched,
            self.problem.is_some(),
            self.locked.iter().cloned().collect::<Vec<_>>().join(","),
            self.unlocked.iter().cloned().collect::<Vec<_>>().join(",")
        );
        for s in self.defs.iter().flatten() {
            let ms: Vec<String> = s
                .missions
                .iter()
                .flatten()
                .map(|m| {
                    format!(
                        "{}/{}/{}c/{}r/{}/{:016x}/{}",
                        m.id,
                        q(&m.name),
                        m.conds.len(),
                        m.rewards.len(),
                        q(&m.parents_str),
                        m.interval.to_bits(),
                        m.participants
                    )
                })
                .collect();
            out.push_str(&format!(
                "season {} name={} cur={} avail={} end={} game={} [{}]\n",
                s.id,
                q(&s.name),
                s.current,
                s.available,
                s.end_date,
                s.game_data.is_some(),
                ms.join(",")
            ));
        }
        for (k, p) in &self.progs {
            out.push_str(&format!(
                "prog {k} [{}] state={} claims={} at={} ever={}\n",
                p.progress.iter().map(i32::to_string).collect::<Vec<_>>().join(","),
                p.state,
                p.claims,
                p.claimed_at,
                p.ever_done
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A season with one mission: 3 steps of one objective, rewarding item 23624.
    fn one_mission() -> Missions {
        let m = Mission {
            id: 1001,
            name: Some("Three dungeons".into()),
            conds: vec![Some(Cond { kind: 0, target: None, amount: 3, time: None })],
            rewards: vec![Some(Reward { kind: 2, target: Some(Json::String("23624".into())), amount: 1 })],
            ..Default::default()
        };
        let season = Season { id: 57, name: None, current: 1, available: 1, end_date: 0, missions: vec![Some(m)], game_data: None };
        Missions { defs: Some(vec![season]), ..Default::default() }
    }

    #[test]
    fn progress_steps_and_the_claim() {
        let mut m = one_mission();
        assert_eq!(m.progress_packet("prog/57,1001,1|57,999,1"), (vec!["57:1001".to_string()], vec![])); // 999 unknown
        assert_eq!(m.progress_packet("pool/#prog/57,1001,2"), (vec![], vec!["57:1001".to_string()]));
        assert_eq!(m.progs["57:1001"].progress, vec![3]);
        assert_eq!(m.progress_packet("prog/57,1001,0"), (vec![], vec![])); // no step
        // finished, so the claim at place 0 is it, with its item reward
        assert_eq!(m.claimed_mission(57, 0), (Some("57:1001".into()), vec![vec![23624]]));
        assert_eq!(m.claimed_mission(58, 0), (None, vec![]));
        assert!(m.untouched(0).is_empty()); // it has progress now
        assert_eq!(one_mission().untouched(0).len(), 1);
        assert_eq!(one_mission().by_key("57:1001").map(|x| x.id), Some(1001));
    }

    #[test]
    fn reads_the_answers() {
        let json = r#"{"seasons":[{"id":3,"name":"Skuld","current":1,"available":1,"endDate":1800000000,"gameData":{"x":1},
            "missions":[{"id":1,"name":"A","conds":[{"type":3,"target":"Pirate Cave","amount":2}],"rewards":[{"type":2,"target":"2594","amount":1}],"interval":1.5,"unknown":[1]}]}]}"#;
        let d = parse_defs(json).unwrap();
        assert_eq!((d[0].id, d[0].missions.len(), d[0].end_date), (3, 1, 1_800_000_000));
        let m = d[0].missions[0].as_ref().unwrap();
        assert_eq!((m.interval, m.rewards[0].as_ref().unwrap().item_id()), (1.5, 2594));
        assert_eq!(parse_defs(r#"{"seasons":[{"gameData":null}]}"#), Err(Thrown));
        assert_eq!(parse_defs(r#"{"seasons":[null]}"#), Err(Thrown));
        let mut ms = Missions::default();
        let player = r#"<Missions><LockedMissions>3,4;x,1</LockedMissions><UnlockedMissions/><Season id="3">1,2:0,1,0,1,170|2,x,0|bad|5,1:1,2,0,0,0</Season></Missions>"#;
        ms.apply_player(player).unwrap();
        assert_eq!(ms.locked.iter().cloned().collect::<Vec<_>>(), ["3:4"]);
        assert_eq!(ms.progs.len(), 3);
        assert_eq!(ms.progs["3:1"], Prog { progress: vec![2, 0], state: 1, claimed_at: 170, claims: 1, ever_done: true });
        assert_eq!(ms.progs["3:2"].progress, vec![0], "a part not a number is 0");
    }
}
