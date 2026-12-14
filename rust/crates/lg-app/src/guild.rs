//! Your guild on the Loot Gobbler server (Java `GobblerServer`'s guild classes and `ItemScore`): the leaderboard,
//! the recent drops, a member's profile, and what a found item is worth.

use crate::server::{long, text};
use lg_world::json::Json;

/// How often a member found an item in one place with that many enchantments (-1 = unknown).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tally {
    pub item_id: i32,
    pub r#where: String,
    pub enchants: i32,
    pub count: i64,
}

/// A guild member and their leaderboard numbers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Member {
    pub id: i64,
    pub ign: String,
    pub guild_rank: i32,
    /// The last upload of any data (0 = never).
    pub last_active: i64,
    pub items: i64,
    pub finds: i64,
    pub fame: i64,
    pub exalts: i64,
    pub characters: i64,
    pub maxed: i64,
    pub points: i64,
    pub tally: Vec<Tally>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Leaderboard {
    pub guild: String,
    pub members: Vec<Member>,
}

/// One drop in the guild feed; `time` is the dropping player's local time.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildDrop {
    pub user_id: i64,
    pub ign: String,
    pub item_id: i32,
    pub time: String,
    pub enchants: i32,
    pub r#where: String,
    pub bag: String,
    pub enchant_ids: Option<Vec<i32>>,
}

/// A member's profile: characters, exaltations, collection counts.
#[derive(Debug, Clone, Default)]
pub struct MemberProfile {
    pub guild: String,
    pub member: Member,
    pub characters: Vec<crate::characters::Char>,
    pub exalts: Vec<(String, Vec<i32>)>,
    /// Item id (as sent) -> copies found.
    pub collection: Vec<(String, i64)>,
}

/// One item in a caravan member's loot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaravanItem {
    pub item_id: i32,
    pub enchants: i32,
    pub bag: String,
    pub time: String,
    pub r#where: String,
    /// The exact time (epoch ms), if the player's client sent it (0: only `time`, their local time, is known).
    pub at: i64,
}

impl CaravanItem {
    /// Whether it was found before `end` (epoch ms, 0: no end), as [`CaravanItem::since`] reads its time.
    pub fn before(&self, end: i64) -> bool {
        end <= 0 || !self.since(end)
    }

    /// Whether it was found since `start` (epoch ms, 0: always): by its exact time when known, else by its time,
    /// the player's local time read as UTC (a few hours off at most), as the server counts it.
    pub fn since(&self, start: i64) -> bool {
        if start <= 0 {
            return true;
        }
        if self.at > 0 {
            return self.at >= start;
        }
        let utc = crate::localtime::instant(start - start.rem_euclid(1000));
        self.time.as_str() >= utc.trim_end_matches('Z')
    }
}

/// One of the game's season tracks (a battle pass) as known: the server's list, or the game's own missions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KnownSeason {
    pub id: i64,
    pub name: String,
    /// When it ends (epoch ms).
    pub end: i64,
}

/// A whole season: the game runs two battle passes in one, the first all season long and the second from half way,
/// both ending together. Its passes' names and ids (the first pass first: the lower id), when it began (epoch ms: the
/// season before's end; 0 not known) and when it ends.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeasonSpan {
    pub ids: Vec<i64>,
    pub names: Vec<String>,
    pub start: i64,
    pub end: i64,
}

/// The seasons known (tracks ending at the same moment are one season), the latest first, each with its start;
/// those over by `now` only when `past`, else all.
pub fn season_spans(known: &[KnownSeason], now: i64, past: bool) -> Vec<SeasonSpan> {
    let mut tracks: Vec<&KnownSeason> = known.iter().filter(|s| s.end > 0).collect();
    tracks.sort_by_key(|s| (s.end, s.id));
    tracks.dedup_by_key(|s| s.id);
    let mut spans: Vec<SeasonSpan> = Vec::new();
    for s in tracks {
        match spans.last_mut() {
            Some(last) if last.end == s.end => {
                last.ids.push(s.id);
                last.names.push(s.name.clone());
            }
            _ => {
                let start = spans.last().map_or(0, |l| l.end);
                spans.push(SeasonSpan { ids: vec![s.id], names: vec![s.name.clone()], start, end: s.end });
            }
        }
    }
    if past {
        spans.retain(|s| s.end <= now);
    }
    spans.reverse();
    spans
}

/// The season running now, as the server knows it from the game: its names (the main one first), when it began
/// (epoch ms; 0: no season before it is known, so everything so far is in it) and when it ends (0: not known yet).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaravanSeason {
    /// The game's ids of the season (its tracks ending together).
    pub ids: Vec<i64>,
    pub names: Vec<String>,
    pub start: i64,
    pub end: i64,
}

/// A caravan member's most played character in the range.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaravanCharacter {
    pub class_type: i32,
    pub class_name: String,
    pub skin: i32,
    pub tex1: i32,
    pub tex2: i32,
    pub fame: i64,
}

/// A guild member in the loot caravan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CaravanMember {
    pub id: i64,
    pub ign: String,
    pub guild_rank: i32,
    /// Bag colour -> items found, in the server's order.
    pub by_bag: Vec<(String, i64)>,
    pub total: i64,
    /// Newest first: from the server at most 120; all of them once the drop log kept on this PC has caught up.
    pub items: Vec<CaravanItem>,
    pub tally: Vec<Tally>,
    pub last_drop: Option<String>,
    pub character: Option<CaravanCharacter>,
    /// Their balloon's colour (0-8), if they picked one.
    pub balloon: Option<i32>,
    /// How their balloon is tied to their wagon (0-4), if they picked it.
    pub tether: Option<i32>,
    /// Their wagon's paint (0-5), if they picked one.
    pub paint: Option<i32>,
    /// Their wagon's wheels (0-3), if they picked them.
    pub wheels: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Caravan {
    pub guild: String,
    pub range: String,
    /// The season running now (servers from before seasons: none, so all of it).
    pub season: CaravanSeason,
    /// The animal pulling the guild's caravan (0 ox, 1 horse, 2 llama, 3 camel), as voted.
    pub animal: i32,
    pub members: Vec<CaravanMember>,
}

fn int(v: Option<&Json>, default: i32) -> i32 {
    match v {
        Some(Json::Number(_) | Json::String(_)) => long(v) as i32,
        _ => default,
    }
}

fn list<T>(v: Option<&Json>, f: impl Fn(&Json) -> T) -> Vec<T> {
    match v {
        Some(Json::Array(a)) => a.iter().map(f).collect(),
        _ => Vec::new(),
    }
}

fn opt_text(v: Option<&Json>) -> Option<String> {
    match v {
        Some(Json::String(s)) => Some(s.clone()),
        _ => None,
    }
}

pub fn tally_of(j: &Json) -> Tally {
    Tally {
        item_id: int(j.get("itemId"), 0),
        r#where: text(j.get("where")),
        enchants: int(j.get("enchants"), -1),
        count: long(j.get("count")),
    }
}

pub fn member_of(j: &Json) -> Member {
    Member {
        id: long(j.get("id")),
        ign: text(j.get("ign")),
        guild_rank: int(j.get("guildRank"), 0),
        last_active: long(j.get("lastActive")),
        items: long(j.get("items")),
        finds: long(j.get("finds")),
        fame: long(j.get("fame")),
        exalts: long(j.get("exalts")),
        characters: long(j.get("characters")),
        maxed: long(j.get("maxed")),
        points: long(j.get("points")),
        tally: list(j.get("tally"), tally_of),
    }
}

pub fn leaderboard_of(j: &Json) -> Leaderboard {
    Leaderboard { guild: text(j.get("guild")), members: list(j.get("members"), member_of) }
}

pub fn drops_of(j: &Json) -> Vec<GuildDrop> {
    list(j.get("drops"), |d| GuildDrop {
        user_id: long(d.get("userId")),
        ign: text(d.get("ign")),
        item_id: int(d.get("itemId"), 0),
        time: text(d.get("time")),
        enchants: int(d.get("enchants"), -1),
        r#where: text(d.get("where")),
        bag: text(d.get("bag")),
        enchant_ids: match d.get("enchantIds") {
            Some(Json::Array(a)) => Some(a.iter().map(|x| int(Some(x), 0)).collect()),
            _ => None,
        },
    })
}

pub fn profile_of(j: &Json) -> MemberProfile {
    let characters = match j.get("characters") {
        Some(c @ Json::Object(_)) => {
            crate::characters::parse_chars(&c.write()).map(|v| v.into_iter().map(|(_, c)| c).collect()).unwrap_or_default()
        }
        _ => Vec::new(),
    };
    let exalts = match j.get("exalts") {
        Some(Json::Object(o)) => o.iter().map(|(k, v)| (k.clone(), list(Some(v), |x| int(Some(x), 0)))).collect(),
        _ => Vec::new(),
    };
    let collection = match j.get("collection") {
        Some(Json::Object(o)) => o.iter().map(|(k, v)| (k.clone(), long(Some(v)))).collect(),
        _ => Vec::new(),
    };
    MemberProfile {
        guild: text(j.get("guild")),
        member: j.get("member").map(member_of).unwrap_or_default(),
        characters,
        exalts,
        collection,
    }
}

/// The guild's vote for the animal pulling its caravan (per battle pass): the one pulling now, the votes so far in
/// the period running (ox, horse, llama, camel), yours, and when the period ends (0: not known yet).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimalVote {
    pub animal: i32,
    pub votes: [i64; 4],
    pub mine: Option<i32>,
    pub ends: i64,
}

pub fn animal_vote_of(j: &Json) -> AnimalVote {
    let votes = match j.get("votes") {
        Some(Json::Array(a)) => std::array::from_fn(|k| long(a.get(k))),
        _ => [0; 4],
    };
    AnimalVote {
        animal: int(j.get("animal"), 0),
        votes,
        mine: match j.get("mine") {
            Some(Json::Number(_)) => Some(int(j.get("mine"), 0)),
            _ => None,
        },
        ends: long(j.get("period").and_then(|p| p.get("end"))),
    }
}

pub fn caravan_of(j: &Json) -> Caravan {
    Caravan {
        guild: text(j.get("guild")),
        range: text(j.get("range")),
        animal: int(j.get("animal"), 0),
        season: match j.get("season") {
            Some(s @ Json::Object(_)) => CaravanSeason {
                ids: list(s.get("ids"), |n| long(Some(n))),
                names: list(s.get("names"), |n| text(Some(n))),
                start: long(s.get("start")),
                end: long(s.get("end")),
            },
            _ => CaravanSeason::default(),
        },
        members: list(j.get("members"), |m| CaravanMember {
            id: long(m.get("id")),
            ign: text(m.get("ign")),
            guild_rank: int(m.get("guildRank"), 0),
            by_bag: match m.get("byBag") {
                Some(Json::Object(o)) => o.iter().map(|(k, v)| (k.clone(), long(Some(v)))).collect(),
                _ => Vec::new(),
            },
            total: long(m.get("total")),
            items: list(m.get("items"), |i| CaravanItem {
                item_id: int(i.get("itemId"), 0),
                enchants: int(i.get("enchants"), -1),
                bag: text(i.get("bag")),
                time: text(i.get("time")),
                r#where: text(i.get("where")),
                at: long(i.get("at")),
            }),
            tally: list(m.get("tally"), tally_of),
            last_drop: opt_text(m.get("lastDrop")),
            character: m.get("character").filter(|c| matches!(c, Json::Object(_))).map(|c| CaravanCharacter {
                class_type: int(c.get("classType"), 0),
                class_name: text(c.get("className")),
                skin: int(c.get("skin"), 0),
                tex1: int(c.get("tex1"), 0),
                tex2: int(c.get("tex2"), 0),
                fame: long(c.get("fame")),
            }),
            balloon: match m.get("balloon") {
                Some(Json::Number(_)) => Some(int(m.get("balloon"), 0)),
                _ => None,
            },
            tether: match m.get("tether") {
                Some(Json::Number(_)) => Some(int(m.get("tether"), 0)),
                _ => None,
            },
            paint: match m.get("paint") {
                Some(Json::Number(_)) => Some(int(m.get("paint"), 0)),
                _ => None,
            },
            wheels: match m.get("wheels") {
                Some(Json::Number(_)) => Some(int(m.get("wheels"), 0)),
                _ => None,
            },
        }),
    }
}

// --- the guild's game mode runs (server `/guild/upe/runs`), to compare them ---

/// One item a game mode run gathered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpeFind {
    pub item_id: i32,
    /// -1 if unknown.
    pub enchants: i32,
    pub r#where: String,
    pub at: i64,
}

/// A guild member's marked game mode run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpeRun {
    pub char_id: i64,
    pub mode: String,
    pub marked_at: i64,
    /// A rule was broken: which (as the client wrote it; empty from an older server) and when.
    pub lost: bool,
    pub why: String,
    pub lost_at: i64,
    /// What the client found worth a look (not against the rules).
    pub notes: Vec<String>,
    pub alive: bool,
    pub character: Option<CaravanCharacter>,
    pub gathered: Vec<UpeFind>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpeMember {
    pub id: i64,
    pub ign: String,
    pub guild_rank: i32,
    pub runs: Vec<UpeRun>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpeBoard {
    pub guild: String,
    pub members: Vec<UpeMember>,
}

pub fn upe_board_of(j: &Json) -> UpeBoard {
    UpeBoard {
        guild: text(j.get("guild")),
        members: list(j.get("members"), |m| UpeMember {
            id: long(m.get("id")),
            ign: text(m.get("ign")),
            guild_rank: int(m.get("guildRank"), 0),
            runs: list(m.get("runs"), |r| UpeRun {
                char_id: long(r.get("charId")),
                mode: text(r.get("mode")),
                marked_at: long(r.get("markedAt")),
                lost: matches!(r.get("lost"), Some(Json::Bool(true))),
                why: text(r.get("why")),
                lost_at: long(r.get("lostAt")),
                notes: list(r.get("notes"), |n| text(Some(n))),
                alive: matches!(r.get("alive"), Some(Json::Bool(true))),
                character: r.get("character").filter(|c| matches!(c, Json::Object(_))).map(|c| CaravanCharacter {
                    class_type: int(c.get("classType"), 0),
                    class_name: text(c.get("className")),
                    skin: int(c.get("skin"), 0),
                    tex1: int(c.get("tex1"), 0),
                    tex2: int(c.get("tex2"), 0),
                    fame: long(c.get("fame")),
                }),
                gathered: list(r.get("gathered"), |g| UpeFind {
                    item_id: int(g.get("itemId"), 0),
                    enchants: int(g.get("enchants"), -1),
                    r#where: text(g.get("where")),
                    at: long(g.get("at")),
                }),
            }),
        }),
    }
}

/// A game mode run's points: the item score without its rarity part (the guild's feed power and difficulty
/// weights), each collectible item counted once, by its first copy, however often and with whatever enchantments
/// it came again. Gives the points and the items that counted (item, where, points), first found first.
pub fn upe_points(data: &lg_gamedata::GameData, w: &crate::server::ScoreWeights, run: &UpeRun) -> (f64, Vec<(i32, String, f64)>) {
    let no_rarity = crate::server::ScoreWeights { rarity: 0.0, ..*w };
    let mut finds: Vec<&UpeFind> = run.gathered.iter().filter(|g| data.items.collectible.contains(&g.item_id)).collect();
    finds.sort_by_key(|g| g.at);
    let mut seen = std::collections::HashSet::new();
    let counted: Vec<(i32, String, f64)> = finds
        .into_iter()
        .filter(|g| seen.insert(g.item_id))
        .map(|g| (g.item_id, g.r#where.clone(), score(data, &no_rarity, g.item_id, &g.r#where, -1)))
        .collect();
    (tenths(counted.iter().map(|c| c.2).sum()), counted)
}

/// Java's `PlayerProfile.rankName`.
pub fn rank_name(rank: i32) -> &'static str {
    match rank {
        40 => "Founder",
        30 => "Leader",
        20 => "Officer",
        10 => "Member",
        _ => "Initiate",
    }
}

// --- Java `ItemScore` ---

/// Java `Math.round(x * 10) / 10.0`.
fn tenths(x: f64) -> f64 {
    (x * 10.0 + 0.5).floor() / 10.0
}

/// The rarity a white bag item that can never be enchanted counts as: between Rare (2) and Legendary (3).
pub const UNENCHANTABLE_RARITY: f64 = 2.5;

/// An item's rarity for the score: its enchantments (0 common to 4 divine; -1 unknown counts as 0), or for a white
/// bag item that cannot be enchanted at all, [`UNENCHANTABLE_RARITY`].
fn rarity_of(data: &lg_gamedata::GameData, item: i32, enchants: i32) -> f64 {
    match data.items.item(item) {
        Some(i) if i.bag_type == 6 && i.enchant_slots.is_none() => UNENCHANTABLE_RARITY,
        _ => f64::from(enchants.clamp(0, 4)),
    }
}

/// The item's points when found in that place with that many enchantments (-1 = unknown, counts as 0).
pub fn score(data: &lg_gamedata::GameData, w: &crate::server::ScoreWeights, item: i32, r#where: &str, enchants: i32) -> f64 {
    let feed = data.items.item(item).map_or(0, |i| i.feed_power.max(0));
    let difficulty = data.difficulty.get(r#where).copied().unwrap_or(0.0);
    tenths(w.feed_power * (f64::from(feed) / 100.0) + w.difficulty * difficulty + w.rarity * rarity_of(data, item, enchants))
}

/// The points of everything in a tally (each item rounded first, so the total matches the items shown).
pub fn total(data: &lg_gamedata::GameData, w: &crate::server::ScoreWeights, tally: &[Tally]) -> f64 {
    tenths(tally.iter().map(|t| t.count as f64 * score(data, w, t.item_id, &t.r#where, t.enchants)).sum())
}

pub(crate) fn grouped(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// Java `ItemScore.format`: "12.5", or "24" for a whole number (thousands grouped).
pub fn format(points: f64) -> String {
    let t = tenths(points);
    if t == t.round() {
        grouped(t as i64)
    } else {
        let whole = t.trunc() as i64;
        let frac = ((t - t.trunc()).abs() * 10.0).round() as i64;
        format!("{}.{frac}", grouped(whole))
    }
}

/// Java `ItemScore.whole`: rounded to whole points, thousands grouped.
pub fn whole(points: f64) -> String {
    grouped((points + 0.5).floor() as i64)
}

/// Java `ItemScore.breakdown`: what an item's points are made of, as (name, value) lines.
pub fn breakdown(data: &lg_gamedata::GameData, item: i32, r#where: &str, enchants: i32) -> Vec<(String, String)> {
    const RARITY: [&str; 5] = ["Common", "Uncommon", "Rare", "Legendary", "Divine"];
    let fp = data.items.item(item).map_or(-1, |i| i.feed_power);
    let rarity = enchants.clamp(0, 4);
    let unenchantable = rarity_of(data, item, enchants) == UNENCHANTABLE_RARITY;
    vec![
        ("FP:".into(), if fp < 0 { "0".into() } else { grouped(i64::from(fp)) }),
        ("Difficulty:".into(), data.difficulty.get(r#where).map_or("Unknown (0)".into(), |d| format(*d))),
        (
            "Rarity:".into(),
            if unenchantable {
                format!("Cannot be enchanted ({})", format(UNENCHANTABLE_RARITY))
            } else if enchants < 0 {
                "Unknown (0)".into()
            } else {
                format!("{} ({rarity})", RARITY[rarity as usize])
            },
        ),
    ]
}

/// Who cleared a quest map stage, and when (ms since 1970).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestMapClear {
    pub user_id: i64,
    pub ign: String,
    pub at: i64,
}

/// A guild quest map: dungeons cleared in order by any member, drawn in a style and colour variant.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestMap {
    pub id: i64,
    pub name: String,
    pub style: String,
    pub variant: i32,
    pub dungeons: Vec<String>,
    /// One per cleared stage, in order.
    pub clears: Vec<QuestMapClear>,
    pub starts_at: i64,
    pub ends_at: i64,
    pub completed_at: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestMaps {
    pub guild: String,
    /// The server's clock.
    pub now: i64,
    pub current: Option<QuestMap>,
    /// Newest first.
    pub past: Vec<QuestMap>,
}

fn quest_map_of(j: &Json) -> QuestMap {
    QuestMap {
        id: long(j.get("id")),
        name: text(j.get("name")),
        style: text(j.get("style")),
        variant: int(j.get("variant"), 0),
        dungeons: list(j.get("dungeons"), |d| text(Some(d))),
        clears: list(j.get("clears"), |c| QuestMapClear { user_id: long(c.get("userId")), ign: text(c.get("ign")), at: long(c.get("at")) }),
        starts_at: long(j.get("startsAt")),
        ends_at: long(j.get("endsAt")),
        completed_at: j.get("completedAt").filter(|v| matches!(v, Json::Number(_))).map(|v| long(Some(v))),
    }
}

pub fn quest_maps_of(j: &Json) -> QuestMaps {
    QuestMaps {
        guild: text(j.get("guild")),
        now: long(j.get("now")),
        current: j.get("current").filter(|c| matches!(c, Json::Object(_))).map(quest_map_of),
        past: list(j.get("past"), quest_map_of),
    }
}

/// A guildmate's look and hits in a run (Java `RunLook`): what their client saved with their visit ("visit"), else
/// how their character of that class looks now ("character").
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunLook {
    pub player: String,
    pub class_type: i32,
    pub skin: i32,
    pub tex1: i32,
    pub tex2: i32,
    pub source: String,
    pub alive: bool,
    pub last_played: i64,
    pub max_hp: i32,
    /// The hits they took, ms after the asked "from".
    pub hit_at: Vec<i64>,
    pub hit_damage: Vec<i32>,
    pub dealt: i64,
    /// Items used from a quick slot and when; None from older clients / servers.
    pub quick_used: Option<Vec<i32>>,
    pub quick_at: Option<Vec<i64>>,
    /// Their own run's boss fights as their client sniffed them (none from older servers / clients).
    pub fights: Vec<RunFight>,
}

/// A guildmate's boss fight from their own DPS record: their damage, the damage they took, their hits; when it began
/// (ms after the asked "from"; far below 0 for records without the time).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunFight {
    pub object_type: i32,
    pub name: String,
    pub fight_start: i64,
    pub fight_ms: i64,
    pub damage: i32,
    pub taken: i32,
    pub hits: Option<i32>,
    pub died: bool,
}

fn run_look_of(j: &Json) -> RunLook {
    let longs = |v: Option<&Json>| list(v, |x| long(Some(x)));
    RunLook {
        player: text(j.get("player")),
        class_type: int(j.get("classType"), 0),
        skin: int(j.get("skin"), 0),
        tex1: int(j.get("tex1"), 0),
        tex2: int(j.get("tex2"), 0),
        source: text(j.get("source")),
        alive: matches!(j.get("alive"), Some(Json::Bool(true))),
        last_played: long(j.get("lastPlayed")),
        max_hp: int(j.get("maxHp"), 0),
        hit_at: longs(j.get("hitAt")),
        hit_damage: list(j.get("hitDamage"), |x| int(Some(x), 0)),
        dealt: long(j.get("dealt")),
        quick_used: matches!(j.get("quickUsed"), Some(Json::Array(_))).then(|| list(j.get("quickUsed"), |x| int(Some(x), 0))),
        quick_at: matches!(j.get("quickAt"), Some(Json::Array(_))).then(|| longs(j.get("quickAt"))),
        fights: list(j.get("fights"), |f| RunFight {
            object_type: int(f.get("objectType"), 0),
            name: text(f.get("name")),
            fight_start: long(f.get("fightStart")),
            fight_ms: long(f.get("fightMs")),
            damage: long(f.get("damage")).clamp(0, i64::from(i32::MAX)) as i32,
            taken: long(f.get("taken")).clamp(-1, i64::from(i32::MAX)) as i32,
            hits: matches!(f.get("hits"), Some(Json::Number(_))).then(|| int(f.get("hits"), 0)),
            died: matches!(f.get("died"), Some(Json::Bool(true))),
        }),
    }
}

/// A run with its guildmates' own sniffed rows in place of what this client only observed of them: per boss fight
/// and guildmate, their fight of the same boss that began nearest (`from`: the start the looks were asked with; by
/// order where the times are not known). Those rows are marked `shared`; each fight's rows sorted by damage again.
pub fn with_shared(
    run: &crate::dps_history::Run,
    looks: &std::collections::HashMap<String, Vec<RunLook>>,
    from: i64,
) -> crate::dps_history::Run {
    const SANE: i64 = 1_000_000_000_000; // epoch ms around 2001: a time that was recorded
    let mut out = run.clone();
    let mut used: std::collections::HashMap<String, Vec<bool>> = std::collections::HashMap::new();
    for b in &mut out.bosses {
        let mut changed = false;
        for p in &mut b.players {
            if p.me {
                continue;
            }
            let key = p.name.to_lowercase();
            let Some(fights) = looks.get(&key).and_then(|l| l.iter().find(|x| x.source == "visit")).map(|l| &l.fights) else { continue };
            let taken = used.entry(key).or_insert_with(|| vec![false; fights.len()]);
            let pick = fights
                .iter()
                .enumerate()
                .filter(|(i, f)| f.object_type == b.object_type && !taken[*i])
                .min_by_key(|(i, f)| {
                    let at = from + f.fight_start;
                    if at >= SANE && b.fight_start >= SANE { (at - b.fight_start).abs() } else { *i as i64 }
                })
                .map(|(i, _)| i);
            let Some(i) = pick else { continue };
            taken[i] = true;
            let f = &fights[i];
            (p.damage, p.taken, p.hits, p.died, p.shared) = (f.damage, f.taken, f.hits, f.died || p.died, true);
            changed = true;
        }
        if changed {
            b.players.sort_by_key(|x| std::cmp::Reverse(x.damage));
        }
    }
    out
}

/// What the server said about a run's guildmates.
#[derive(Debug, Clone, PartialEq)]
pub enum Looks {
    Asking,
    /// The server could not answer (stays so until the server changes).
    Failed,
    /// By lower-case name.
    Got(std::collections::HashMap<String, Vec<RunLook>>),
}

/// Java `Guildmates`: the other members' names (lower case), and per finished visit what the server has of them.
#[derive(Debug, Default)]
pub struct Mates {
    pub names: std::collections::HashSet<String>,
    /// By "dungeon/start": the answer, and (while a guildmate who fought with you is not there yet) when to ask again
    /// with the visit's dungeon, from and to.
    pub looks: std::collections::HashMap<String, Looks>,
    pub(crate) retries: Vec<(i64, String, String, i64, i64)>,
    /// Answers that may want a retry: key, dungeon, from, to.
    pub(crate) pending_retry: Vec<(String, String, i64, i64)>,
    pub(crate) account: String,
    /// Goes up with every answer, so views know to redraw.
    pub version: u64,
}

/// A guildmate's client syncs their visit a little after they left: until all who fought with you are there, the
/// server is asked again every RETRY_MS, until RETRY_FOR_MS after you left the dungeon.
pub const RETRY_MS: i64 = 20_000;
pub const RETRY_FOR_MS: i64 = 180_000;

impl Mates {
    /// The guildmates in the run's damage table (not you), by lower-case name, first row seen.
    pub fn fought<'a>(&self, run: Option<&'a crate::dps_history::Run>, dungeon: &str) -> Vec<(String, &'a crate::dps_history::PlayerRow)> {
        let mut out: Vec<(String, &crate::dps_history::PlayerRow)> = Vec::new();
        let Some(run) = run.filter(|r| !self.names.is_empty() && !r.guild_hall && r.dungeon == dungeon) else { return out };
        for b in &run.bosses {
            for p in &b.players {
                let key = p.name.to_lowercase();
                if !p.me && self.names.contains(&key) && !out.iter().any(|(k, _)| *k == key) {
                    out.push((key, p));
                }
            }
        }
        out
    }

    /// Java `with` / `withLooks`: the guildmates who fought with you, each as (name, class, skin, tex1, tex2) in the
    /// look the server has for them: their own visit's, else (only if no look of theirs was seen here) their
    /// character of that class as it looks now (living and last played first).
    pub fn with(
        &self,
        key: &str,
        fought: &[(String, &crate::dps_history::PlayerRow)],
        transform_skins: &std::collections::HashSet<i32>,
    ) -> Vec<(String, i32, i32, i32, i32)> {
        let looks = match self.looks.get(key) {
            Some(Looks::Got(l)) => Some(l),
            _ => None,
        };
        fought
            .iter()
            .map(|(k, p)| {
                let plain = (p.name.clone(), p.class_type, p.skin, p.tex1, p.tex2);
                let Some(list) = looks.and_then(|l| l.get(k)) else { return plain };
                if let Some(l) = list.iter().find(|l| l.source == "visit" && l.class_type == p.class_type) {
                    return (p.name.clone(), p.class_type, l.skin, l.tex1, l.tex2);
                }
                let seen = (p.skin > 0 && !transform_skins.contains(&p.skin)) || p.tex1 != 0 || p.tex2 != 0;
                if seen {
                    return plain;
                }
                list.iter()
                    .filter(|l| l.source == "character" && l.class_type == p.class_type)
                    .max_by(|a, b| a.alive.cmp(&b.alive).then(a.last_played.cmp(&b.last_played)))
                    .map_or(plain.clone(), |l| (p.name.clone(), p.class_type, l.skin, l.tex1, l.tex2))
            })
            .collect()
    }

    /// Java `awaited`: who fought with you but whose own visit is not on the server yet.
    pub fn awaited(&self, key: &str, fought: &[(String, &crate::dps_history::PlayerRow)]) -> Vec<String> {
        let Some(Looks::Got(looks)) = self.looks.get(key) else { return Vec::new() };
        fought
            .iter()
            .filter(|(k, _)| !looks.get(k).is_some_and(|l| l.iter().any(|x| x.source == "visit")))
            .map(|(_, p)| p.name.clone())
            .collect()
    }
}

/// A dungeon's name in a URL.
fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => (b as char).to_string(),
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The call asking for a run's guildmates.
pub fn run_looks_path(dungeon: &str, from: i64, to: i64) -> String {
    format!("/guild/looks?dungeon={}&from={from}&to={to}", url_encode(dungeon))
}

pub fn run_looks_of(j: &Json) -> std::collections::HashMap<String, Vec<RunLook>> {
    let mut by: std::collections::HashMap<String, Vec<RunLook>> = std::collections::HashMap::new();
    for l in list(j.get("looks"), run_look_of) {
        by.entry(l.player.to_lowercase()).or_default().push(l);
    }
    by
}

/// A guildmate's most completed dungeon in the days asked, and their look in the latest of those runs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Favorite {
    pub dungeon: String,
    pub count: i64,
    pub class_type: i32,
    pub skin: i32,
    pub tex1: i32,
    pub tex2: i32,
}

/// Numbers about one guildmate over the days asked (Java `MemberFacts`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemberFacts {
    pub user_id: i64,
    pub ign: String,
    pub favorite: Option<Favorite>,
    pub deaths: i64,
    pub fame: i64,
    pub dealt: i64,
    pub taken: i64,
    pub hits: i64,
    pub in_ms: i64,
    pub exalts: i64,
    /// The character they played last (only its look).
    pub look: Option<Favorite>,
    pub loot: i64,
    pub played: i64,
    pub st_sets: i64,
    pub peak_dps: f64,
    pub runs: i64,
    /// The dungeon visit they gained the most fame in.
    pub best_run: Option<(String, i64)>,
}

fn favorite_of(j: &Json) -> Option<Favorite> {
    matches!(j, Json::Object(_)).then(|| Favorite {
        dungeon: text(j.get("dungeon")),
        count: long(j.get("count")),
        class_type: int(j.get("classType"), 0),
        skin: int(j.get("skin"), 0),
        tex1: int(j.get("tex1"), 0),
        tex2: int(j.get("tex2"), 0),
    })
}

/// The facts and the two guildmates who ran the most dungeons together (a, b, count).
pub fn facts_of(j: &Json) -> (Vec<MemberFacts>, Option<(i64, i64, i64)>) {
    let members = list(j.get("members"), |m| MemberFacts {
        user_id: long(m.get("userId")),
        ign: text(m.get("ign")),
        favorite: m.get("favorite").and_then(favorite_of),
        deaths: long(m.get("deaths")),
        fame: long(m.get("fame")),
        dealt: long(m.get("dealt")),
        taken: long(m.get("taken")),
        hits: long(m.get("hits")),
        in_ms: long(m.get("inMs")),
        exalts: long(m.get("exalts")),
        look: m.get("look").and_then(favorite_of),
        loot: long(m.get("loot")),
        played: long(m.get("played")),
        st_sets: long(m.get("stSets")),
        peak_dps: match m.get("peakDps") {
            Some(Json::Number(n)) => n.parse().unwrap_or(0.0),
            _ => 0.0,
        },
        runs: long(m.get("runs")),
        best_run: m.get("bestRun").filter(|b| matches!(b, Json::Object(_))).map(|b| (text(b.get("dungeon")), long(b.get("fame")))),
    });
    let friends =
        j.get("friends").filter(|f| matches!(f, Json::Object(_))).map(|f| (long(f.get("a")), long(f.get("b")), long(f.get("count"))));
    (members, friends)
}

/// What came in so far for the Profile's guild card: the caravan, the quest maps, the facts, a failure.
type Loaded = (Option<Caravan>, Option<QuestMaps>, Option<(Vec<MemberFacts>, Option<(i64, i64, i64)>)>, Option<crate::server::Error>);

/// The Profile's guild card (Java `ProfileView.loadGuild`): your wagon (all time), the current quest map, the facts
/// of the last days; loaded together.
#[derive(Debug, Default)]
pub struct ProfileGuild {
    pub name: Option<String>,
    pub wagon: Option<CaravanMember>,
    pub map: Option<QuestMap>,
    /// What to say instead (logged out, the error); None once loaded.
    pub note: Option<String>,
    /// The load failed (the card words it: it knows your guild).
    pub error: Option<crate::server::Error>,
    pub facts: Vec<MemberFacts>,
    pub friends: Option<(i64, i64, i64)>,
    pub(crate) waiting: Vec<&'static str>,
    pub(crate) again: bool,
    pub stale: bool,
    pub(crate) got: Loaded,
    pub version: u64,
}

// --- Java `GuildUpe`: a gUPE trade checked against the partner's own report ---

pub const MATCH_MS: i64 = 120_000;
pub const REPORT_WAIT_MS: i64 = 5 * 60_000;
pub const ASK_EVERY_MS: i64 = 15_000;

/// A trade as a guildmate's client reported it (the parts the check reads).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportedTrade {
    pub at: i64,
    pub partner: Option<String>,
    pub mode: String,
    pub standing: bool,
    /// (item, gathered in their run)
    pub gave: Vec<(i32, bool)>,
}

/// The guildmates' reports: (ign, their trades).
pub fn guild_upe_of(j: &Json) -> Vec<(String, Vec<ReportedTrade>)> {
    list(j.get("members"), |m| {
        let trades = list(m.get("trades"), |t| ReportedTrade {
            at: long(t.get("at")),
            partner: match t.get("partner") {
                Some(Json::String(s)) => Some(s.clone()),
                _ => None,
            },
            mode: text(t.get("mode")),
            standing: matches!(t.get("standing"), Some(Json::Bool(true))),
            gave: list(t.get("gave"), |g| (int(g.get("item"), 0), matches!(g.get("clean"), Some(Json::Bool(true))))),
        });
        (text(m.get("ign")), trades)
    })
}

/// Java `verdict`: the verdict on a trade from the guild's reports (ok, why), or None if the partner's report is not
/// there (yet).
pub fn verdict(trade: &crate::upe::Trade, members: &[(String, Vec<ReportedTrade>)]) -> Option<(bool, Option<String>)> {
    let partner = trade.partner.to_lowercase();
    let Some((_, trades)) = members.iter().find(|(ign, _)| ign.to_lowercase() == partner) else {
        return Some((false, Some(format!("{} is not in your Loot Gobbler guild", trade.partner))));
    };
    let theirs = trades.iter().find(|t| {
        (t.at - trade.at).abs() <= MATCH_MS
            && (trade.me.trim().is_empty() || t.partner.as_ref().is_none_or(|p| p.eq_ignore_ascii_case(&trade.me)))
    })?;
    if !crate::upe::guild(&theirs.mode) || !theirs.standing {
        return Some((false, Some(format!("{} was not playing a standing guild run (gPPE, gUPE...)", trade.partner))));
    }
    // everything that came in must be among what they gave, and gathered in their run
    let mut gave = theirs.gave.clone();
    for got in &trade.got {
        let Some(i) = gave.iter().position(|g| g.0 == got.item) else {
            return Some((false, Some(format!("{}'s report does not list an item you got ({})", trade.partner, got.item))));
        };
        let (_, clean) = gave.remove(i);
        if !clean {
            return Some((false, Some(format!("{} gave an item their run had not gathered itself", trade.partner))));
        }
    }
    Some((true, None))
}

/// The trades being checked: the trade, when to ask next, how long the server was asked without an answer.
#[derive(Debug, Default)]
pub struct GuildUpe {
    pub(crate) waiting: Vec<(crate::upe::Trade, i64, i64)>,
    /// Decided: (character, trade time, ok, why), for the app's UPE record.
    pub verdicts: Vec<(i32, i64, bool, Option<String>)>,
}

/// Your clear, kept on the map until the server has it (the upload takes a moment).
#[derive(Debug, Clone, Default)]
pub struct PendingClear {
    clear: QuestMapClear,
    map: i64,
    stage: usize,
    until: i64,
    pub uploaded: bool,
}

/// What the Guild tab shows (Java `GuildPanel`'s state): None until loaded.
#[derive(Debug, Default)]
pub struct GuildState {
    pub board: Option<Result<Leaderboard, crate::server::Error>>,
    pub drops: Option<Result<Vec<GuildDrop>, crate::server::Error>>,
    /// The member shown (clicked last) and their profile once loaded.
    pub member: Option<(i64, Option<Result<MemberProfile, crate::server::Error>>)>,
    pub(crate) loading: u8,
    /// This load failed: both show its error (Java `allOf`).
    pub(crate) failed: bool,
    /// A leaderboard waiting for the caravan's tallies (servers from before item scores).
    pub(crate) board_wait: Option<Leaderboard>,
    /// Bumped on each load, so views redraw.
    pub version: u64,
    /// The loot caravan (Java `CaravanView`): None until loaded; loading, asked again meanwhile, to load when shown.
    pub caravan: Option<Result<Caravan, crate::server::Error>>,
    /// The caravan as the server sent it (the drop log's items are added to a copy of it).
    pub(crate) caravan_raw: Option<Caravan>,
    /// The server's last caravan to save (with whose it is), and whether it is new.
    pub caravan_saved: Option<String>,
    pub caravan_dirty: bool,
    /// The vote for the caravan's animal, as last asked (None until then).
    pub animal_vote: Option<AnimalVote>,
    /// The season end the caravan was asked again for (once it has passed: the new season's caravan).
    pub(crate) season_reload: i64,
    /// Your drops put onto your wagon that the server's answers do not have yet: (your id, name, the drop).
    pub(crate) unsent: Vec<(i64, String, CaravanItem)>,
    pub(crate) caravan_loading: bool,
    pub(crate) caravan_again: bool,
    pub caravan_stale: bool,
    /// The server could not be reached for the caravan (no answer, or it is down): the last one known stays shown,
    /// and is asked for again as usual until an answer comes.
    pub caravan_offline: bool,
    /// The quest maps (Java `QuestMapView`): None until loaded; the server's clock minus ours.
    pub quest_maps: Option<Result<QuestMaps, crate::server::Error>>,
    pub(crate) maps_loading: bool,
    pub(crate) maps_again: bool,
    pub maps_stale: bool,
    pub skew: i64,
    pub pending: Option<PendingClear>,
    /// The guild's game mode runs: None until loaded; loading, asked again meanwhile.
    pub upe: Option<Result<UpeBoard, crate::server::Error>>,
    pub(crate) upe_loading: bool,
    pub(crate) upe_again: bool,
    /// The guild's drops kept on this PC: the caravan's items once it has caught up.
    pub log: crate::drop_log::DropLog,
    /// Every season track the server knows (its `/seasons`), as last asked.
    pub seasons: Vec<KnownSeason>,
}

fn add_clear(m: &mut QuestMap, c: QuestMapClear) {
    m.clears.push(c);
    if m.clears.len() == m.dungeons.len() {
        m.completed_at = m.clears.last().map(|c| c.at);
    }
}

fn boss_damage(run: &crate::dps_history::Run) -> bool {
    run.bosses.iter().any(|b| b.players.iter().any(|p| p.me && p.damage > 0))
}

/// Java `bagName`: the bag colour the server files a drop under ("Boosted Orange" is Orange, unknown is Other).
pub fn bag_name(bag: &str) -> String {
    let b = bag.trim();
    let b = b.strip_prefix("Boosted ").map_or(b, str::trim);
    let mut c = b.chars();
    match c.next() {
        None => "Other".into(),
        Some(f) => f.to_uppercase().chain(c).collect(),
    }
}

impl GuildState {
    /// Java `QuestMapView.cleared`: a run of yours just ended; if it clears the current stage (the same rules as
    /// the server's: its dungeon, after the last clear, with your boss damage), the map moves on right away.
    pub fn cleared(&mut self, run: &crate::dps_history::Run, me_id: i64, me_ign: &str, now: i64) {
        let skew = self.skew;
        let Some(Ok(maps)) = &mut self.quest_maps else { return };
        let Some(m) = &mut maps.current else { return };
        if run.guild_hall || m.completed_at.is_some() {
            return;
        }
        let n = m.clears.len();
        if n >= m.dungeons.len() || now + skew >= m.ends_at {
            return;
        }
        let unlock = if n == 0 { m.starts_at } else { m.clears[n - 1].at };
        if run.start < unlock || !run.dungeon.eq_ignore_ascii_case(&m.dungeons[n]) || !boss_damage(run) {
            return;
        }
        let c = QuestMapClear { user_id: me_id, ign: me_ign.into(), at: run.start };
        self.pending = Some(PendingClear { clear: c.clone(), map: m.id, stage: n, until: now + 3 * 60_000, uploaded: false });
        add_clear(m, c);
        self.version += 1;
    }

    /// Java `keepPending`: a reload before your run reached the server would take your clear back: it stays on the
    /// map until then; after that the server's answer counts.
    pub(crate) fn keep_pending(&mut self, now: i64) {
        let Some(pc) = &self.pending else { return };
        let Some(Ok(maps)) = &mut self.quest_maps else { return };
        let Some(m) = &mut maps.current else { return };
        let theirs = m.clears.len() > pc.stage && m.clears[pc.stage].user_id != pc.clear.user_id;
        if pc.uploaded || theirs || m.id != pc.map || now > pc.until || m.clears.len() > pc.stage {
            self.pending = None; // the server has the final say now
        } else if m.completed_at.is_none() && m.clears.len() == pc.stage {
            add_clear(m, pc.clear.clone());
        }
    }

    /// Java `CaravanView.dropped`: one of your drops onto your wagon right away (the server counts it once the
    /// upload is in); kept until then, so the caravan built again from the server's answers still shows it.
    pub fn dropped(&mut self, item_id: i32, find: &crate::collection::Find, me_id: i64, me_ign: &str) {
        let item = CaravanItem {
            item_id,
            bag: bag_name(&find.bag),
            time: find.time.clone(),
            r#where: find.r#where.clone(),
            enchants: find.enchant_ids.as_ref().map_or(find.enchants, |e| e.len() as i32),
            at: find.at,
        };
        self.unsent.push((me_id, me_ign.to_string(), item.clone()));
        let Some(Ok(c)) = &mut self.caravan else { return };
        add_item(c, me_id, me_ign, item);
        self.version += 1;
    }

    /// The season the caravan counts (the server's): its start and end (ms), when known.
    pub fn season_range(&self) -> Option<(i64, i64)> {
        self.caravan_raw.as_ref().map(|c| (c.season.start, c.season.end)).filter(|(s, e)| *s > 0 && *e > 0)
    }

    /// The season running now, as the server knows it: its key (its lowest id), None while not known.
    pub fn season_key(&self) -> Option<String> {
        self.caravan_raw.as_ref().and_then(|c| c.season.ids.iter().min()).map(|id| id.to_string())
    }

    /// Your drops the server does not have yet onto the caravan built from its answers; those it has are let go.
    pub(crate) fn add_unsent(&mut self, c: &mut Caravan) {
        let same = |a: &CaravanItem, b: &CaravanItem| a.item_id == b.item_id && a.time == b.time && a.r#where == b.r#where;
        self.unsent.retain(|(id, _, item)| !c.members.iter().any(|m| m.id == *id && m.items.iter().any(|i| same(i, item))));
        for (id, ign, item) in &self.unsent {
            add_item(c, *id, ign, item.clone());
        }
    }
}

/// One drop of a member's onto their wagon (the member added if not listed yet), newest first.
fn add_item(c: &mut Caravan, id: i64, ign: &str, item: CaravanItem) {
    let m = match c.members.iter().position(|x| x.id == id) {
        Some(i) => &mut c.members[i],
        None => {
            c.members.push(CaravanMember { id, ign: ign.into(), ..Default::default() });
            c.members.last_mut().expect("just added")
        }
    };
    if !m.tally.is_empty() || m.total == 0 {
        // older servers send no tally: the score comes from the items then
        match m.tally.iter_mut().find(|t| t.item_id == item.item_id && t.enchants == item.enchants && t.r#where == item.r#where) {
            Some(t) => t.count += 1,
            None => m.tally.push(Tally { item_id: item.item_id, r#where: item.r#where.clone(), enchants: item.enchants, count: 1 }),
        }
    }
    match m.by_bag.iter_mut().find(|(b, _)| *b == item.bag) {
        Some((_, n)) => *n += 1,
        None => m.by_bag.push((item.bag.clone(), 1)),
    }
    let time = item.time.clone();
    m.items.insert(0, item);
    m.total += 1;
    m.last_drop = Some(time);
}

#[cfg(test)]
mod tests {
    use super::{KnownSeason, SeasonSpan, season_spans};

    /// The two battle passes of a season (ending together) are one season; a season starts at the one before's end;
    /// the first known has no start.
    #[test]
    fn a_seasons_two_passes_are_one_season() {
        let k = |id: i64, name: &str, end: i64| KnownSeason { id, name: name.into(), end };
        let known = vec![
            k(59, "Frostbound Trials", 3_000),
            k(57, "Slithering Trenches", 2_000),
            k(55, "The Whispers of Skuld", 2_000),
            // reported twice
            k(55, "The Whispers of Skuld", 2_000),
        ];
        let skuld = SeasonSpan {
            ids: vec![55, 57],
            names: vec!["The Whispers of Skuld".into(), "Slithering Trenches".into()],
            start: 0,
            end: 2_000,
        };
        let frost = SeasonSpan { ids: vec![59], names: vec!["Frostbound Trials".into()], start: 2_000, end: 3_000 };
        assert_eq!(season_spans(&known, 2_500, false), vec![frost.clone(), skuld.clone()]);
        assert_eq!(season_spans(&known, 2_500, true), vec![skuld]);
        // the second pass of the season running now, listed from half way: still one season
        let mut more = known.clone();
        more.push(k(61, "Second Pass", 3_000));
        let all = season_spans(&more, 2_500, false);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].ids, vec![59, 61]);
        assert_eq!(all[0].start, 2_000);
    }

    use super::*;

    #[test]
    fn guildmates_own_numbers_replace_the_observed() {
        use crate::dps_history::{Boss, PlayerRow, Run};
        let t0 = 1_800_000_000_000;
        let row = |name: &str, me: bool, damage: i32| PlayerRow { name: name.into(), me, damage, taken: 7, ..Default::default() };
        let boss = |start: i64| Boss {
            object_type: 9,
            fight_start: start,
            fight_ms: 60_000,
            players: vec![row("Me", true, 500), row("Bob", false, 300), row("Zed", false, 200)],
            ..Default::default()
        };
        // the same boss twice; Bob's record has both, the later first
        let run = Run { dungeon: "Nest".into(), start: t0, bosses: vec![boss(t0 + 100_000), boss(t0 + 400_000)], ..Default::default() };
        let fight =
            |at: i64, damage: i32| RunFight { object_type: 9, fight_start: at, damage, taken: 55, hits: Some(3), ..Default::default() };
        let j = lg_world::json::parse(
            r#"{"looks":[{"player":"Bob","source":"visit","fights":[{"objectType":9,"fightStart":401000,"damage":900,"taken":55,"hits":3},{"objectType":9,"fightStart":99000,"damage":800,"taken":44}]}]}"#,
        )
        .expect("json");
        let looks = run_looks_of(&j);
        assert_eq!(looks["bob"][0].fights[0], fight(401_000, 900));
        let out = with_shared(&run, &looks, t0);
        let (first, second) = (&out.bosses[0].players, &out.bosses[1].players);
        // each fight by its time; Bob above you now, Zed as observed
        assert_eq!((first[0].name.as_str(), first[0].damage, first[0].taken, first[0].hits, first[0].shared), ("Bob", 800, 44, None, true));
        assert_eq!((second[0].name.as_str(), second[0].damage, second[0].hits), ("Bob", 900, Some(3)));
        assert!(first.iter().any(|p| p.name == "Zed" && p.damage == 200 && !p.shared));
    }

    #[test]
    fn gupe_verdicts_as_java() {
        use crate::upe::{Trade, TradeItem};
        let trade = Trade {
            at: 1_000_000,
            char_id: 5,
            me: "Me".into(),
            partner: "Pal".into(),
            mode: "gUPE".into(),
            standing: true,
            gave: Vec::new(),
            got: vec![TradeItem { item: 7, enchants: None, clean: false }],
            status: crate::upe::CHECKING.into(),
            why: None,
        };
        let report = |at: i64, mode: &str, standing: bool, gave: Vec<(i32, bool)>| ReportedTrade {
            at,
            partner: Some("me".into()),
            mode: mode.into(),
            standing,
            gave,
        };
        let none: Vec<(String, Vec<ReportedTrade>)> = vec![("Other".into(), vec![])];
        assert_eq!(verdict(&trade, &none), Some((false, Some("Pal is not in your Loot Gobbler guild".into()))));
        let waiting = vec![("pal".into(), vec![report(1_000_000 + MATCH_MS + 1, "gUPE", true, vec![(7, true)])])];
        assert_eq!(verdict(&trade, &waiting), None, "too far apart: not their report");
        let ok = vec![("PAL".into(), vec![report(1_050_000, "gUPE", true, vec![(7, true)])])];
        assert_eq!(verdict(&trade, &ok), Some((true, None)));
        let dirty = vec![("Pal".into(), vec![report(1_050_000, "gUPE", true, vec![(7, false)])])];
        assert_eq!(verdict(&trade, &dirty).map(|v| v.0), Some(false));
        let plain = vec![("Pal".into(), vec![report(1_050_000, "UPE", true, vec![(7, true)])])];
        assert!(verdict(&trade, &plain).is_some_and(|v| !v.0 && v.1.unwrap().contains("standing guild run")));
        let missing = vec![("Pal".into(), vec![report(1_050_000, "gUPE", true, vec![(8, true)])])];
        assert!(verdict(&trade, &missing).is_some_and(|v| v.1.unwrap().contains("does not list an item you got (7)")));
    }

    /// Your drop stays on your wagon when the caravan is built again from the server's answers, until they have it;
    /// the rest of your items stay too.
    #[test]
    fn your_drop_stays_until_the_server_has_it() {
        let old = |k: i32| CaravanItem { item_id: k, time: format!("2026-01-01T00:00:{:02}", k % 60), ..Default::default() };
        let from_server = |items: Vec<CaravanItem>| Caravan {
            members: vec![CaravanMember { id: 1, ign: "Me".into(), total: items.len() as i64, items, ..Default::default() }],
            ..Default::default()
        };
        let mut g = GuildState { caravan: Some(Ok(from_server((0..200).map(old).collect()))), ..Default::default() };
        let find = crate::collection::Find::of("drop", 0, "Nest", "White", 5, "2026-11-27T18:30:00");
        g.dropped(777, &find, 1, "Me");
        let shown = |g: &GuildState| match &g.caravan {
            Some(Ok(c)) => c.members[0].items.iter().map(|i| i.item_id).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        assert_eq!((shown(&g)[0], shown(&g).len()), (777, 201), "on top, none of the others cut");
        // built again from an answer without it: still there
        let mut c = from_server((0..200).map(old).collect());
        g.add_unsent(&mut c);
        assert_eq!((c.members[0].items[0].item_id, c.members[0].total), (777, 201));
        // the server has it: let go, not twice
        let mut with = (0..200).map(old).collect::<Vec<_>>();
        with.insert(0, CaravanItem { item_id: 777, time: find.time.clone(), r#where: "Nest".into(), ..Default::default() });
        let mut c = from_server(with);
        g.add_unsent(&mut c);
        assert_eq!((c.members[0].items.iter().filter(|i| i.item_id == 777).count(), g.unsent.len()), (1, 0));
    }

    /// A white bag item that can never be enchanted counts as rarity 2.5; one that can, as its enchantments.
    #[test]
    fn unenchantable_white_bag_items_count_as_rarity_two_and_a_half() {
        let mut data = lg_gamedata::GameData::default();
        let item = |id: i32, slots: bool| {
            let mut i = lg_gamedata::items::Item::new(id);
            i.bag_type = 6;
            i.feed_power = 0;
            if slots {
                i.enchant_slots = Some(lg_gamedata::items::EnchantSlots {
                    pool: String::new(),
                    slot_chance: vec![1.0],
                    seasonal_mod: 0.0,
                    forge_mod: 0.0,
                    dust: None,
                    dust_amounts: Vec::new(),
                });
            }
            i
        };
        data.items.insert(item(1, false));
        data.items.insert(item(2, true));
        let w = crate::server::ScoreWeights { feed_power: 0.0, difficulty: 0.0, rarity: 2.0 };
        assert_eq!((score(&data, &w, 1, "", 0), score(&data, &w, 1, "", -1)), (5.0, 5.0));
        assert_eq!((score(&data, &w, 2, "", 0), score(&data, &w, 2, "", 3)), (0.0, 6.0));
        assert_eq!(breakdown(&data, 1, "", 0)[2].1, "Cannot be enchanted (2.5)");
    }

    #[test]
    fn reads_the_animal_vote() {
        let j = lg_world::json::parse(r#"{"animal":3,"period":{"start":5,"end":99},"votes":[1,0,2,4],"mine":2}"#).expect("json");
        assert_eq!(animal_vote_of(&j), AnimalVote { animal: 3, votes: [1, 0, 2, 4], mine: Some(2), ends: 99 });
        let none = lg_world::json::parse(r#"{"animal":0,"period":{"start":0,"end":0},"votes":[0,0,0,0],"mine":null}"#).expect("json");
        assert_eq!(animal_vote_of(&none).mine, None);
    }

    #[test]
    fn formats_as_java() {
        assert_eq!(
            (format(24.0), format(12.46), format(1234.5), whole(1234.5)),
            ("24".into(), "12.5".into(), "1,234.5".into(), "1,235".into())
        );
    }
}
