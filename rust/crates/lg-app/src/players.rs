//! Whose records the app keeps: your own (the main player's, in the app's folder) or, when the sniffer sees
//! another player (another account played on this computer), that player's own, in `players/<name>` inside it.
//! Only the main player's records go to the Loot Gobbler server and the guild.

use std::path::{Path, PathBuf};

/// How long the login's fetches wait for the player's name before they are made anyway (for the records active).
pub const HELLO_WAIT_MS: i64 = 15_000;

#[derive(Debug, Default)]
pub struct Players {
    /// The app's folder (none: one set of records only, as in a replay).
    pub root: Option<PathBuf>,
    /// The main player's name (empty: none seen yet; the first seen is the main player).
    pub main: String,
    /// The other player whose records are kept now (None: the main player's).
    pub active: Option<String>,
    /// The player object whose name was looked at last.
    pub checked: i32,
    /// A login token whose fetches wait for the player's name: it and when it came.
    pub waiting: Option<(String, i64)>,
    /// The player object of the map before the login, not looked at until the new map's comes.
    pub stale: Option<i32>,
}

impl Players {
    /// Playing as another than the main player.
    pub fn other(&self) -> bool {
        self.active.is_some()
    }

    /// The folder of the records active, under the app's folder `own`.
    pub fn folder(&self, own: &Path) -> PathBuf {
        match &self.active {
            Some(n) => own.join("players").join(file_name(n)),
            None => own.to_path_buf(),
        }
    }

    /// The player a name is (None: the main player).
    pub fn of(&self, name: &str) -> Option<String> {
        (!name.trim().eq_ignore_ascii_case(self.main.trim())).then(|| name.trim().to_string())
    }
}

impl crate::App {
    /// The app's folder taken as the main player's, whose name its records know (if any yet).
    pub fn players_from(&mut self, own: &Path) {
        self.players.root = Some(own.to_path_buf());
        self.players.main = match self.profile.ign.trim() {
            "" => self.characters.player_name.clone().unwrap_or_default(),
            n => n.to_string(),
        };
    }

    /// The game server packets come from or go to (the live capture's), and the game client talking to it if known.
    pub fn game_server(&mut self, ip: [u8; 4], client: Option<crate::environment::Env>) {
        let was = self.env.env;
        if self.env.server_seen(ip, client) || self.env.env != was {
            self.log_env();
        }
    }

    /// The login: the game servers' lists asked for, if the server played on is in neither yet.
    pub(crate) fn judge_env(&mut self, token: &str, now: i64) {
        if !self.env.wants_lists(now) {
            return;
        }
        let live = self.web.servers(token, false);
        let testing = self.web.servers(token, true);
        self.env.lists(live.as_deref(), testing.as_deref(), now);
        self.log_env();
    }

    fn log_env(&self) {
        let what = match self.env.env {
            crate::environment::Env::Production => "the live game",
            crate::environment::Env::Testing => "the testing game: nothing is tracked there",
            crate::environment::Env::Unknown => "not known which game: tracked as the live game",
        };
        crate::applog::line("app", &format!("game server {}: {what}", self.env.server_text()));
    }

    /// Whose records: once your player's name is known, another player than the one kept has their records
    /// switched in; then the login's fetches waiting are made (or made anyway after a while).
    pub(crate) fn check_player(&mut self, now: i64) {
        if self.players.root.is_none() {
            return;
        }
        if self.world.me().is_none() {
            self.players.stale = None;
        }
        let seen = match self.world.me() {
            Some(me) if me.id != self.players.checked && Some(me.id) != self.players.stale => match self.world.display_name(me) {
                Ok(Some(n)) if !n.trim().is_empty() => Some((me.id, n)),
                _ => None,
            },
            _ => None,
        };
        if let Some((id, name)) = seen {
            self.players.checked = id;
            if self.players.main.trim().is_empty() {
                self.players.main = name.trim().to_string();
            }
            let who = self.players.of(&name);
            if who != self.players.active {
                self.switch_player(who, now);
            }
        } else if !self.players.waiting.as_ref().is_some_and(|(_, at)| now - at >= HELLO_WAIT_MS) {
            return;
        }
        if let Some((token, _)) = self.players.waiting.take() {
            let _ = self.hello(&token, now);
        }
    }

    /// The records of another player (None: the main player's) switched in, those kept so far saved first.
    fn switch_player(&mut self, who: Option<String>, now: i64) {
        let Some(root) = self.players.root.clone() else { return };
        if let Err(e) = self.save_changed(&root) {
            crate::applog::err(&format!("cannot save before switching players: {e}"));
        }
        crate::applog::line(
            "app",
            &match &who {
                Some(n) => format!("playing as {n}, not {}: their own records", self.players.main),
                None => format!("playing as {} again", self.players.main),
            },
        );
        self.players.active = who;
        let dir = self.players.folder(&root);
        let mut world = std::mem::replace(&mut self.world, lg_world::World::new(lg_gamedata::GameData::default()));
        world.dungeon_stats = Default::default();
        let data = crate::files::holds_data(&dir).then_some(dir.as_path());
        let mut fresh = crate::App::importing(world, now, data);
        // what is not a player's own stays
        fresh.heard = std::mem::take(&mut self.heard);
        fresh.chat = std::mem::take(&mut self.chat);
        std::mem::swap(&mut fresh.web, &mut self.web);
        fresh.token = self.token.take();
        std::mem::swap(&mut fresh.zone, &mut self.zone);
        fresh.server = std::mem::take(&mut self.server);
        fresh.sync = std::mem::take(&mut self.sync);
        fresh.unsynced = std::mem::take(&mut self.unsynced);
        fresh.env = std::mem::take(&mut self.env);
        fresh.players = std::mem::take(&mut self.players);
        *self = fresh;
    }
}

/// A name as a folder's (the game's names are letters only; anything else is left out).
fn file_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    if n.is_empty() { "unnamed".into() } else { n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders() {
        let mut p = Players { main: "Eggawii".into(), ..Default::default() };
        assert_eq!(p.of("eggawii"), None, "the main player, whatever the case");
        assert_eq!(p.of("Alt"), Some("Alt".into()));
        assert_eq!(p.folder(Path::new("own")), PathBuf::from("own"));
        p.active = Some("Al/t".into());
        assert_eq!(p.folder(Path::new("own")), Path::new("own").join("players").join("Alt"));
    }

    #[test]
    fn another_player_keeps_their_own_records() {
        let own = std::env::temp_dir().join(format!("lg-players-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(&own).unwrap();
        let world = || lg_world::World::new(lg_gamedata::GameData::default());
        let mut app = crate::App::start(world(), 0, &own, None).unwrap();
        app.profile.update(Some("Main"), None, None, 1);
        app.profile.set_paint(2, 1);
        app.save_changed(&own).unwrap();
        let mut app = crate::App::start(world(), 0, &own, None).unwrap();
        assert_eq!(app.players.main, "Main");
        // another player: records of their own, the main player's left as they were
        app.switch_player(Some("Alt".into()), 5);
        app.unsynced.clear(); // the main player's changes saved on switching: theirs to sync later
        assert!(app.profile.ign.is_empty() && app.profile.paint.is_none());
        app.profile.update(Some("Alt"), None, None, 6);
        app.save_changed(&own).unwrap();
        assert!(app.unsynced.is_empty() && app.sync_changes().0.is_empty(), "nothing of theirs synced");
        assert!(own.join("players").join("Alt").join("profile.json").exists());
        assert!(std::fs::read_to_string(own.join("profile.json")).unwrap().contains("Main"));
        // back: the main player's again
        app.switch_player(None, 7);
        assert_eq!((app.profile.ign.as_str(), app.profile.paint), ("Main", Some(2)));
        app.switch_player(Some("Alt".into()), 8);
        assert_eq!(app.profile.ign, "Alt");
        std::fs::remove_dir_all(&own).unwrap();
    }
}
