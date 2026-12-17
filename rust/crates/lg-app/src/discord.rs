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
}

#[cfg(test)]
mod tests {
    use super::*;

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
