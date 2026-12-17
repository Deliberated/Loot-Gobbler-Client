//! Sharing loot to Discord (Java `Webhooks`, `DiscordAlerts`): the webhooks saved, and the latest shareable
//! bag that dropped for you, kept until it is shared (nothing is posted by itself).

use crate::properties::Properties;
use lg_world::json::{self, Json};

/// The setting the webhooks are saved in (as Java: a JSON list of `{"url","name"}`), and the one Java had first.
pub const KEY: &str = "discordWebhooks";
const LEGACY_KEY: &str = "discordWebhook";

/// A webhook: its URL and an optional name to tell it by.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Hook {
    pub url: String,
    pub name: String,
}

/// Java `Discord.isWebhookUrl`.
pub fn is_webhook_url(url: &str) -> bool {
    let url = url.trim();
    [
        "https://discord.com/api/webhooks/",
        "https://discordapp.com/api/webhooks/",
        "https://ptb.discord.com/api/webhooks/",
        "https://canary.discord.com/api/webhooks/",
    ]
    .iter()
    .any(|p| url.starts_with(p))
}

/// Webhooks from a JSON list of `{"url","name"}` (nothing from anything else).
pub fn hooks_of(j: &Json) -> Vec<Hook> {
    match j {
        Json::Array(a) => a
            .iter()
            .map(|h| Hook {
                url: h.get("url").and_then(|v| v.as_string().ok()).unwrap_or_default(),
                name: h.get("name").and_then(|v| v.as_string().ok()).unwrap_or_default(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The webhooks saved (Java's single first one when no list was saved yet).
pub fn hooks(props: &Properties) -> Vec<Hook> {
    let listed = props.get(KEY).and_then(|t| json::parse(t).ok()).map(|j| hooks_of(&j));
    match listed {
        Some(l) => l,
        None => props
            .get(LEGACY_KEY)
            .filter(|u| is_webhook_url(u))
            .map_or_else(Vec::new, |u| vec![Hook { url: u.trim().to_string(), name: String::new() }]),
    }
}

/// Where shared loot goes: your own webhooks and the guild's (set by your server's admins), each once.
pub fn all_hooks(props: &Properties, guild: &[Hook]) -> Vec<Hook> {
    let mut all = hooks(props);
    for g in guild {
        if !all.iter().any(|h| h.url.trim() == g.url.trim()) {
            all.push(g.clone());
        }
    }
    all
}

/// The webhooks as saved.
pub fn hooks_value(hooks: &[Hook]) -> String {
    Json::Array(
        hooks
            .iter()
            .map(|h| Json::Object(vec![("url".into(), Json::String(h.url.clone())), ("name".into(), Json::String(h.name.clone()))]))
            .collect(),
    )
    .write()
}

/// A bag's colour: "White", "Orange", "Red", "Cyan", "Blue", "Purple"... (a boosted bag as its plain one).
pub fn bag_colour(bag: i32) -> &'static str {
    let name = lg_gamedata::LOOT_BAGS.iter().find(|(id, _)| *id == bag).map_or("Loot", |(_, n)| *n);
    match name.trim_start_matches("B.") {
        "Teal" => "Cyan",
        "Egg Basket" | "Egg" => "Egg",
        n => n,
    }
}

/// The latest bag that dropped for you that can be shared.
#[derive(Debug, Clone, PartialEq)]
pub struct ShareBag {
    pub at: i64,
    /// The bag's object id in the world: it can be shared while it lies there.
    pub id: i32,
    /// The map it lies on (its seed): leaving it ends the sharing.
    pub map_seed: i32,
    /// Where it was last seen, in tiles: gone from the world while you are far from there, it is only out of sight.
    pub pos: Option<(f32, f32)>,
    /// Its object type (a loot bag).
    pub bag: i32,
    /// What was in it (item ids) and their enchantment codes.
    pub items: Vec<i32>,
    pub enchants: Vec<String>,
    /// Where (the map's name) and whose (your character's name).
    pub map: String,
    pub who: String,
    /// Your character's look then: its sprite (skin, else class) and dyes.
    pub look: (i32, i32, i32),
    /// Shared already.
    pub shared: bool,
    /// Gone from the world (emptied, vanished or the map left; not just out of sight): no longer shared.
    pub gone: bool,
}

impl ShareBag {
    /// "White", "Orange" or "Red".
    pub fn colour(&self) -> &'static str {
        bag_colour(self.bag)
    }

    /// Whether it can be shared now: not yet shared, and the bag still lies there.
    pub fn ready(&self, _now: i64) -> bool {
        !self.shared && !self.gone
    }
}

/// A dungeon visit's shareable loot, gathered bag by bag as it dropped: to share all of it on one card.
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonLoot {
    /// The visit's start (`Visit.start`): which visit it is.
    pub start: i64,
    /// The dungeon (the map's name) and its seed: offered once you left it.
    pub map: String,
    pub map_seed: i32,
    pub who: String,
    pub look: (i32, i32, i32),
    /// The bags that dropped with something shareable (object type, how many).
    pub bags: Vec<(i32, u32)>,
    /// Their shareable items (id, enchantment code).
    pub items: Vec<(i32, String)>,
    /// Every visit start in this dungeon (one more each time the app started again inside it).
    pub visits: Vec<i64>,
    /// Posted already: not offered again, also after a restart.
    pub shared: bool,
}

/// The file the dungeons' loot is kept in, so a restart inside a dungeon keeps what dropped before it.
pub const DUNGEON_LOOT_FILE: &str = "dungeon_loot.json";

impl DungeonLoot {
    /// Whether this is the loot of the visit that started then.
    pub fn of(&self, start: i64) -> bool {
        self.start == start || self.visits.contains(&start)
    }

    /// Its post's key: new once more dropped, so the loot so far can be shared again.
    pub fn key(&self) -> i64 {
        self.start + self.items.len() as i64
    }
}

/// What the Share overlay posts.
pub enum ShareOffer<'a> {
    Bag(&'a ShareBag),
    Dungeon(&'a DungeonLoot),
}

/// The dungeons' loot kept, if any.
pub fn dungeon_loot_load(dir: &std::path::Path) -> Vec<DungeonLoot> {
    std::fs::read_to_string(dir.join(DUNGEON_LOOT_FILE)).map(|t| dungeon_loot_parse(&t)).unwrap_or_default()
}

/// The dungeons' loot in the file's text.
pub fn dungeon_loot_parse(text: &str) -> Vec<DungeonLoot> {
    let Ok(Json::Array(a)) = json::parse(text) else { return Vec::new() };
    let long = |v: Option<&Json>| v.and_then(|j| j.as_string().ok()).and_then(|s| s.parse::<i64>().ok());
    let int = |v: Option<&Json>| v.and_then(|j| j.as_int().ok());
    let text = |v: Option<&Json>| v.and_then(|j| j.as_string().ok()).unwrap_or_default();
    let list = |v: Option<&Json>| match v {
        Some(Json::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    a.iter()
        .filter_map(|e| {
            let start = long(e.get("start"))?;
            let look = list(e.get("look"));
            let at = |i: usize| look.get(i).and_then(|j| j.as_int().ok()).unwrap_or(0);
            Some(DungeonLoot {
                start,
                map: text(e.get("map")),
                map_seed: int(e.get("seed")).unwrap_or(-1),
                who: text(e.get("who")),
                look: (at(0), at(1), at(2)),
                bags: list(e.get("bags"))
                    .iter()
                    .filter_map(|b| Some((int(b.get("bag"))?, u32::try_from(int(b.get("n"))?).ok()?)))
                    .collect(),
                items: list(e.get("items")).iter().filter_map(|i| Some((int(i.get("id"))?, text(i.get("enchants"))))).collect(),
                visits: list(e.get("visits")).iter().filter_map(|v| v.as_string().ok()?.parse().ok()).collect(),
                shared: e.get("shared").and_then(|j| j.as_string().ok()).is_some_and(|s| s == "true"),
            })
        })
        .collect()
}

/// The file's text.
pub fn dungeon_loot_json(all: &[DungeonLoot]) -> String {
    let s = |t: &str| Json::String(t.to_string());
    let n = |v: i64| Json::Number(v.to_string());
    let parts: Vec<String> = all
        .iter()
        .map(|d| {
            Json::Object(vec![
                ("start".into(), n(d.start)),
                ("map".into(), s(&d.map)),
                ("seed".into(), n(i64::from(d.map_seed))),
                ("who".into(), s(&d.who)),
                ("look".into(), Json::Array(vec![n(i64::from(d.look.0)), n(i64::from(d.look.1)), n(i64::from(d.look.2))])),
                (
                    "bags".into(),
                    Json::Array(
                        d.bags
                            .iter()
                            .map(|b| Json::Object(vec![("bag".into(), n(i64::from(b.0))), ("n".into(), n(i64::from(b.1)))]))
                            .collect(),
                    ),
                ),
                (
                    "items".into(),
                    Json::Array(
                        d.items
                            .iter()
                            .map(|i| Json::Object(vec![("id".into(), n(i64::from(i.0))), ("enchants".into(), s(&i.1))]))
                            .collect(),
                    ),
                ),
                ("visits".into(), Json::Array(d.visits.iter().map(|v| n(*v)).collect())),
                ("shared".into(), Json::Bool(d.shared)),
            ])
            .write()
        })
        .collect();
    format!("[{}]", parts.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dungeon_loot_reads_back() {
        let all = vec![DungeonLoot {
            start: 1_766_000_000_000,
            map: "Oryx's Sanctuary".into(),
            map_seed: -12345,
            who: "Gunshit".into(),
            look: (775, 16777216, 0),
            bags: vec![(1292, 2), (1708, 1)],
            items: vec![(2591, "AQID".into()), (3150, String::new())],
            visits: vec![1_766_000_000_000, 1_766_000_300_000],
            shared: true,
        }];
        let dir = std::env::temp_dir().join(format!("lg-dungeon-loot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(DUNGEON_LOOT_FILE), dungeon_loot_json(&all)).unwrap();
        assert_eq!(dungeon_loot_load(&dir), all);
        assert!(all[0].of(1_766_000_300_000) && !all[0].of(5));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hooks_read_back() {
        let hooks = vec![
            Hook { url: "https://discord.com/api/webhooks/1/a".into(), name: "Guild \"loot\"".into() },
            Hook { url: "https://discord.com/api/webhooks/2/b".into(), name: String::new() },
        ];
        let mut props = Properties::default();
        props.set_in_memory(KEY, &hooks_value(&hooks));
        assert_eq!(super::hooks(&props), hooks);
        assert!(is_webhook_url(" https://discord.com/api/webhooks/1/a"));
        assert!(!is_webhook_url("https://example.com/api/webhooks/1/a"));
    }
}
