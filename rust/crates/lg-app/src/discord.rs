//! Sharing loot to Discord (Java `Webhooks`, `DiscordAlerts`): the webhooks saved, and the latest white, orange, red or cyan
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

/// The bags that can be shared: white (UT), orange (ST) and red, boosted or not.
pub const SHARE_BAGS: [i32; 8] = [1292, 1296, 1295, 1727, 1708, 1728, 1289, 1725];

/// A shareable bag's colour: "White", "Orange", "Red" or "Cyan".
pub fn bag_colour(bag: i32) -> &'static str {
    match bag {
        1292 | 1296 => "White",
        1708 | 1728 => "Red",
        1289 | 1725 => "Cyan",
        _ => "Orange",
    }
}

/// The latest bag that dropped for you that can be shared.
#[derive(Debug, Clone, PartialEq)]
pub struct ShareBag {
    pub at: i64,
    /// The bag's object id in the world: it can be shared while it lies there.
    pub id: i32,
    /// Its object type (one of [`SHARE_BAGS`]).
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
    /// Gone from the world (emptied, vanished, out of sight or the map left): no longer shared.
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
