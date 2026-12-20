//! Loot Gobbler's own records, built from the world as the packets come (Java: the `lootgobbler` package).
//!
//! [`App`] hands each packet on as the Java app's `Register` does: first to the world (`TomatoPacketCapture`), then
//! to the app's own listeners, in the order the app registers them; where one throws, the rest are skipped. What the
//! world tells the app while it works ([`lg_world::Event`]) is taken right after, in order.

pub mod amulet_saves;
pub mod applog;
pub mod assets;
pub mod char_list;
pub mod characters;
pub mod chat;
pub mod collection;
pub mod discord;
pub mod dps_history;
pub mod drop_log;
pub mod dungeon_visits;
pub mod environment;
pub mod exalt_store;
pub mod fame_bonus;
pub mod files;
pub mod friends;
pub mod gson;
pub mod gson_out;
pub mod guild;
pub mod holdings;
pub mod item_cooldowns;
pub mod item_use;
pub mod java;
pub mod levelling;
pub mod loadout;
pub mod localtime;
pub mod login;
pub mod loot_events;
pub mod loot_road;
pub mod missions;
pub mod moonlight;
pub mod patterns;
pub mod pc_stats;
mod pc_stats_table;
pub mod pet_store;
pub mod playbag;
pub mod players;
pub mod profile;
pub mod properties;
pub mod quest_graph;
pub mod quest_route;
pub mod realm_character;
pub mod reports;
pub mod resources;
pub mod saddlebag_log;
pub mod same_run;
pub mod save_procs;
pub mod server;
pub mod shared_logs;
pub mod st_forge;
pub mod suspects;
pub mod sync;
pub mod tinkerer;
pub mod upe;
pub mod web;

use lg_protocol::packets::Decoded;
use lg_world::{Abort, Event, World};

/// The packets the app takes: those the world is fed, and those the app's own listeners are registered for (Java:
/// `ItemUse.install`): forging, pets, drops, purchases, rewards, trades, quests.
pub const FED: &[u8] = &[
    101, 25, 30, 75, 90, 35, 103, 64, 62, 13, 46, 12, 42, 10, 92, 166, 44, 67, 114, 117, 55, 95, 6, 34, 88, 183, 118, 119, 16, 19, 22, 93,
    172, 149, 150, 115, 86, 36, 14, 58, 96, 163, 165,
];

/// HELLO: your login token. The app is handed it only where its web answers come from files (replays), or from the
/// game once that part is built.
pub const HELLO: u8 = 74;

/// Packets unknown to the packet table the app still reads, raw (Java: `PacketDebug.problem` -> `ItemUse.raw`).
pub const RAW: &[u8] = &[item_use::USE_REQUEST, item_use::USE_RESULT];

/// Something the app heard that may make a sound (the window decides, by the settings, and plays it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// A loot bag of yours dropped: its object type, its eight slots' items and enchantment codes, and whether
    /// Java's loot panel showed it (then its item and enchant pings sound).
    Bag { object_type: i32, items: Vec<i32>, enchants: Vec<String>, shown: bool },
    /// An object came into view (entity and dungeon pings).
    Object(i32),
    /// A chat line: its channel, whether you wrote it, its text.
    Chat { channel: chat::Channel, from_me: bool, text: String },
    /// Someone asked to trade with you.
    Trade,
}

/// How many dungeon visits' loot is kept to share.
pub const DUNGEON_LOOT_KEPT: usize = 30;

pub struct App {
    pub world: World,
    /// What was heard since the window last took it (`take_heard`).
    pub heard: Vec<Heard>,
    pub characters: characters::Characters,
    pub profile: profile::Profile,
    pub collection: collection::Collection,
    pub holdings: holdings::Holdings,
    pub loot_events: loot_events::LootEvents,
    pub upe: upe::Upe,
    pub item_use: item_use::ItemUse,
    pub tinkerer: tinkerer::Tinkerer,
    pub dps_history: dps_history::DpsHistory,
    pub dungeon_visits: dungeon_visits::DungeonVisits,
    pub exalts: exalt_store::ExaltStore,
    pub moonlight: moonlight::Moonlight,
    pub amulet_saves: amulet_saves::AmuletSaves,
    /// The other items that save you when hit low on life.
    pub save_procs: save_procs::SaveProcs,
    /// Forge resources per side and each game mode run's bank (see `resources`).
    pub resources: resources::Resources,
    /// What went into and out of each pet's saddlebag, and when.
    pub saddlebag_log: saddlebag_log::SaddlebagLog,
    /// What the app understands of the player from their dungeons (see `playbag`).
    pub playbag: playbag::Playbag,
    /// Each character's dungeons and the loot that ended them (see `loot_road`), worked out from the records.
    pub loot_roads: loot_road::LootRoads,
    /// Each character's levels and stat pots on the way to 8/8 (see `levelling`).
    pub levelling: levelling::Levelling,
    pub cooldowns: item_cooldowns::ItemCooldowns,
    pub vitals: item_cooldowns::Vitals,
    pub pets: pet_store::PetStore,
    pub friends: friends::Friends,
    /// The chat while the app runs.
    pub chat: chat::Chat,
    /// Tomato's exaltation progress per class (`RealmCharacter.exalts`): from the login's fetches, then from the
    /// game's exaltation packets.
    pub realm_exalts: realm_character::Exalts,
    /// The game's web API (answers from files in a replay).
    pub web: Box<dyn web::Web>,
    /// Requests for the game's web API waiting to be run off the window's thread (token, job), when the web
    /// answers in the background.
    pub web_jobs: Vec<(String, web::Job)>,
    /// The login token last sent (Java: `TomatoData.token`).
    pub token: Option<String>,
    /// The exaltations were asked for once (Java: `updatedExaltStats`).
    pub updated_exalts: bool,
    /// Java `LootGUI.update`: the exaltations came, so the loot boxes show (and ping).
    pub loot_shown: bool,
    /// The latest bag with something shareable that dropped for you, until shared (the "Share this bag" overlay).
    pub share_bag: Option<discord::ShareBag>,
    /// The latest dungeon visits' shareable loot, oldest first (this session's; at most [`DUNGEON_LOOT_KEPT`]).
    pub dungeon_loot: Vec<discord::DungeonLoot>,
    /// `dungeon_loot` changed: written with the other files.
    pub dungeon_loot_dirty: bool,
    /// This PC's id: the key of its own counts in the synced dungeon statistics ("" before the data folder is read).
    pub device_id: String,
    /// The other PCs' dungeon statistics changed: written with the other files.
    pub dungeon_stats_others_dirty: bool,
    pub friends_asked: i64,
    pub missions: missions::Missions,
    pub zone: localtime::Zone,
    /// The Loot Gobbler server and the sync with it (the app's network thread makes the calls).
    pub server: server::Connection,
    pub sync: sync::ServerSync,
    /// The synced kinds whose files were written before the sync looked (writing clears their `dirty`): handed
    /// to it by `sync_changes`, so a change saved at once (a packet's) still goes up.
    pub unsynced: Vec<&'static str>,
    /// The live game or the testing one (nothing is tracked on the testing game).
    pub env: environment::Environment,
    /// Whose records are kept: the main player's, or another player's of their own.
    pub players: players::Players,
}

/// Borrows what LootEvents writes into; seeding the holdings on their first use, as Java's `Holdings.get()` does.
macro_rules! records {
    ($app:ident, $time:expr) => {
        records!($app, $time, true)
    };
    ($app:ident, $time:expr, $seed:expr) => {{
        let ctx = holdings::Ctx { data: $app.world.data(), now: $app.world.now(), time: $time };
        if $seed {
            $app.holdings.seed_once(&ctx, &$app.characters.living());
        }
        loot_events::Records { ctx, characters: &mut $app.characters, collection: &mut $app.collection, holdings: &mut $app.holdings }
    }};
}

macro_rules! upe_ctx {
    ($app:ident) => {
        upe::Ctx { data: $app.world.data(), zone: &$app.zone, now: $app.world.now() }
    };
}

/// Java `Util.getHourTime`: "HH:mm:ss" from a local date-time ("yyyy-mm-ddTHH:MM[:SS]").
fn hour_time(t: &str) -> String {
    let hm = t.get(11..).unwrap_or("");
    if hm.len() == 5 { format!("{hm}:00") } else { hm.to_string() }
}

impl App {
    /// The loot roads as the records have them now (worked out again only when those changed).
    pub fn refresh_loot_roads(&mut self) {
        let data = self.world.data();
        self.loot_roads.refresh(
            &self.dungeon_visits,
            &self.characters,
            &self.collection,
            &self.holdings.places,
            &self.holdings.journal,
            &self.zone,
            data,
        );
    }

    /// One loot road of the runs `keep` lets through (the dungeon visit, whose it is), of every character together;
    /// `key` names what `keep` lets through, for the cache.
    pub fn merged_loot_road(&self, key: &str, keep: &dyn Fn(&dungeon_visits::Visit, i32) -> bool) -> std::sync::Arc<loot_road::Road> {
        self.loot_roads.merged_cached(key, || {
            loot_road::merged(
                &self.dungeon_visits,
                &self.characters,
                &self.collection,
                &self.holdings.places,
                &self.holdings.journal,
                &self.zone,
                self.world.data(),
                keep,
            )
        })
    }

    /// The app started at `now` (ms since 1970; 0 for a replay, whose clock only starts with its packets).
    pub fn new(world: World, now: i64) -> App {
        App::importing(world, now, None)
    }

    /// The runs and dungeons the Java app kept from before the oldest ones here (this app once kept only its newest
    /// 300 runs and 500 dungeons, dropping older ones): taken in from the Java app's folder, read only. True if any.
    pub fn take_older_battles(&mut self, java_data: &std::path::Path) -> bool {
        let oldest_run = self.dps_history.runs.iter().map(|r| r.start).min().unwrap_or(i64::MAX);
        let runs: Vec<_> = dps_history::DpsHistory::import(java_data).runs.into_iter().filter(|r| r.start < oldest_run).collect();
        let took_runs = !runs.is_empty();
        if took_runs {
            self.dps_history.runs.extend(runs);
            self.dps_history.runs.sort_by_key(|r| std::cmp::Reverse(r.start));
            self.dps_history.dirty = true;
        }
        let oldest_visit = self.dungeon_visits.visits.iter().map(|v| v.start).min().unwrap_or(i64::MAX);
        let visits: Vec<_> = dungeon_visits::DungeonVisits::import(java_data, &self.dps_history, &self.exalts)
            .visits
            .into_iter()
            .filter(|v| v.start < oldest_visit)
            .collect();
        let took_visits = !visits.is_empty();
        if took_visits {
            self.dungeon_visits.visits.extend(visits);
            self.dungeon_visits.visits.sort_by_key(|v| std::cmp::Reverse(v.start));
            self.dungeon_visits.dirty = true;
        }
        took_runs || took_visits
    }

    /// The same, taking over what the Java app kept in its folder (only read, never changed): so far the exalts,
    /// the amulet saves, the pets and the friends.
    pub fn importing(world: World, now: i64, java_data: Option<&std::path::Path>) -> App {
        let exalts = java_data.map(exalt_store::ExaltStore::import).unwrap_or_default();
        let amulet_saves = java_data.map(amulet_saves::AmuletSaves::import).unwrap_or_default();
        let dps_history = java_data.map(dps_history::DpsHistory::import).unwrap_or_default();
        // Java's DungeonVisits without a file makes a visit for every run kept (none in a new app)
        let dungeon_visits = match java_data {
            Some(d) => dungeon_visits::DungeonVisits::import(d, &dps_history, &exalts),
            None => dungeon_visits::DungeonVisits::default(),
        };
        let mut profile = java_data.map(profile::Profile::import).unwrap_or_default();
        profile.start(&exalts.changes, now);
        let mut characters = java_data.map(characters::Characters::import).unwrap_or_default();
        // Java's char-list.xml: the list saved at the last login (read on the first enchantment lookup)
        characters.saved_list = java_data.and_then(|d| std::fs::read_to_string(d.join("char-list.xml")).ok());
        characters.fill_base_stats();
        characters.redecode_dungeons();
        let mut app = App {
            world,
            heard: Vec::new(),
            characters,
            profile,
            collection: java_data.map(collection::Collection::import).unwrap_or_default(),
            holdings: java_data.map(holdings::Holdings::import).unwrap_or_default(),
            loot_events: loot_events::LootEvents::default(),
            upe: java_data.map(upe::Upe::import).unwrap_or_default(),
            item_use: item_use::ItemUse::default(),
            tinkerer: java_data.map(tinkerer::Tinkerer::import).unwrap_or_default(),
            dps_history,
            dungeon_visits,
            exalts,
            moonlight: moonlight::Moonlight::default(),
            amulet_saves,
            save_procs: save_procs::SaveProcs::default(),
            resources: java_data.map(resources::Resources::load).unwrap_or_default(),
            saddlebag_log: java_data.map(saddlebag_log::SaddlebagLog::load).unwrap_or_default(),
            playbag: java_data.map(playbag::Playbag::load).unwrap_or_default(),
            loot_roads: loot_road::LootRoads::default(),
            levelling: java_data.map(levelling::Levelling::load).unwrap_or_default(),
            cooldowns: item_cooldowns::ItemCooldowns::new(),
            vitals: item_cooldowns::Vitals::default(),
            pets: java_data.map(pet_store::PetStore::import).unwrap_or_default(),
            friends: java_data.map(friends::Friends::import).unwrap_or_default(),
            chat: chat::Chat::default(),
            realm_exalts: realm_character::Exalts::new(),
            web: Box::new(web::Offline::default()),
            web_jobs: Vec::new(),
            token: None,
            updated_exalts: false,
            loot_shown: false,
            share_bag: None,
            dungeon_loot: java_data.map(discord::dungeon_loot_load).unwrap_or_default(),
            dungeon_loot_dirty: false,
            device_id: String::new(),
            dungeon_stats_others_dirty: false,
            friends_asked: 0,
            missions: java_data.map(missions::Missions::import).unwrap_or_default(),
            zone: localtime::Zone::system(),
            server: Default::default(),
            sync: Default::default(),
            unsynced: Vec::new(),
            env: Default::default(),
            players: Default::default(),
        };
        // the guild's drops kept from last time
        if let Some(d) = java_data {
            app.server.guild.log = drop_log::DropLog::import(d);
            app.server.caravan_import(d);
        }
        // the playbag as the visits have it now
        app.playbag.refresh(&app.dungeon_visits, &app.dps_history, &app.characters, app.world.data());
        app.refresh_loot_roads();
        // TomatoData.bootload: Tomato's dungeon statistics
        if let Some(ds) = java_data.and_then(|d| lg_world::loot::DungeonStats::import(&d.join("dungeon.stats"))) {
            app.world.dungeon_stats = ds;
        }
        // this PC's id (its own share of counted records on the server), and the other PCs' counts kept from last time
        if let Some(d) = java_data {
            app.device_id = shared_logs::device_id(d);
            app.world.dungeon_stats.others = shared_logs::others_load(d);
        }
        // the app builds every store at startup (Java: ServerSync.get()): Holdings seeds itself from the saved
        // characters then
        let time = app.zone.local_date_time(now);
        let ctx = holdings::Ctx { data: app.world.data(), now, time: &time };
        app.holdings.seed_once(&ctx, &app.characters.living());
        // trackStSets at startup: the ST sets done in the collection kept
        let sets = &app.world.data().st_sets;
        app.profile.count_st_sets(sets, &app.collection, &app.zone, now);
        app
    }

    fn playing(&self) -> i32 {
        self.characters.playing().map_or(0, |c| c.char_id)
    }

    /// Game Modes: a run started or ended (Java `Upe.mark`).
    pub fn upe_mark(&mut self, char_id: i32, on: bool, mode: Option<&str>, no_pet: Option<bool>) {
        let c = upe_ctx!(self);
        self.upe.mark(&c, char_id, on, mode, no_pet);
    }

    /// Java `Upe.tradeChecked`, at `now`.
    pub fn upe_trade_checked(&mut self, char_id: i32, at: i64, ok: bool, why: Option<String>, now: i64) {
        let c = upe::Ctx { data: self.world.data(), zone: &self.zone, now };
        self.upe.trade_checked(&c, char_id, at, ok, why, now);
    }

    /// Game Modes: a run's mode changed (Java `Upe.setMode`).
    pub fn upe_mode(&mut self, char_id: i32, mode: &str) {
        let c = upe_ctx!(self);
        self.upe.set_mode(&c, char_id, mode);
    }

    /// Game Modes: playing without a pet on or off (Java `Upe.setNoPet`).
    pub fn upe_no_pet(&mut self, char_id: i32, no_pet: bool) {
        self.upe.set_no_pet(char_id, no_pet);
    }

    /// One packet captured at `now` (ms since 1970).
    pub fn packet(&mut self, p: &Decoded, now: i64) -> Result<(), Abort> {
        self.world.set_time(now);
        // the testing game: nothing tracked (its server told at the login)
        if let Decoded::Hello(h) = p {
            self.judge_env(&h.access_token, now);
        }
        if self.env.testing() {
            return Ok(());
        }
        // another player than before: their own records
        self.check_player(now);
        // while your character is not known yet (started in the middle of a map): your last class and name for it
        if self.world.world_player_id <= 0 {
            self.world.fallback_class = self.characters.last_played_char().map_or(0, |c| c.class_type);
            self.world.fallback_name = self.characters.player_name.clone();
        }
        let r = self.handle(p, now);
        if r.is_err() {
            self.events(now);
        }
        self.after(now);
        r
    }

    /// A packet the packet table doesn't know (Java hands 195 and 196 to `ItemUse.raw`).
    pub fn raw(&mut self, id: u8, body: &[u8], now: i64) {
        self.world.set_time(now);
        if self.env.testing() {
            return;
        }
        let time = self.zone.local_date_time(now);
        let playing = self.playing();
        let c = upe_ctx!(self);
        self.item_use.raw(&c, &self.loot_events, &mut self.collection, &mut self.upe, playing, id, body, &time);
        let ability = self.world.me().and_then(|m| m.value(lg_world::stats::INVENTORY_0 + 1));
        for item in std::mem::take(&mut self.item_use.requested) {
            self.cooldowns.used(item, now);
            if Some(item) == ability {
                self.cooldowns.ability_used(&self.world, now);
            }
        }
        self.after(now);
    }

    /// What the records' listeners do after a change (Java: the UPE rules hear of vault changes as they happen, the
    /// profile counts the ST sets on a thread of its own).
    fn after(&mut self, now: i64) {
        // nobody listening (no window): only the newest are kept
        if self.heard.len() > 1000 {
            self.heard.drain(..self.heard.len() - 1000);
        }
        self.vault_changes();
        if self.missions.refetch_at > 0 && now >= self.missions.refetch_at {
            self.missions.refetch_at = 0;
            self.fetch_missions(now);
        }
        if std::mem::take(&mut self.collection.changed) {
            let sets = &self.world.data().st_sets;
            self.profile.count_st_sets(sets, &self.collection, &self.zone, now);
        }
    }

    fn vault_changes(&mut self) {
        let c = upe_ctx!(self);
        for v in std::mem::take(&mut self.holdings.vault_changes) {
            let held = |v: Vec<holdings::Slot>| v.into_iter().map(|s| (s.item, s.enchant_ids)).collect::<Vec<_>>();
            self.upe.vault_changed(&c, &v.key, v.before_at, &held(v.before), v.now_at, &held(v.now));
        }
    }

    fn handle(&mut self, p: &Decoded, now: i64) -> Result<(), Abort> {
        let time = self.zone.local_date_time(now);
        match p {
            // TomatoPacketCapture: the world's tick, then (DpsGUI.updateNewTickPacket) the app's per-tick work
            Decoded::NewTick(_) => {
                self.world.tick_part(p)?;
                self.events(now);
                // DpsGUI.updateNewTickPacket: the run history's live snapshot, the visit's hits, then the rest
                let f = self.world.fight();
                self.dps_history.live_tick(&f, now);
                self.dungeon_visits.hits(&f, &self.characters, false, now);
                self.moonlight.tick(&self.world, &mut self.dungeon_visits, now);
                self.amulet_saves.tick(&self.world, &mut self.dungeon_visits, now);
                self.save_procs.tick(&self.world, &mut self.dungeon_visits, now);
                if let Some(me) = self.world.me() {
                    let id = me.char_id;
                    let seasonal = self.characters.get(id).is_some_and(|c| c.seasonal);
                    let standing = self.upe.runs.get(&id).is_some_and(|r| r.marked && r.standing());
                    self.resources.tick(&self.world, seasonal, standing, now);
                }
                self.cooldowns.armor_tick(&self.world, now);
                self.vitals.tick(&self.world, now);
                let me = self.world.me().cloned();
                let mut r = records!(self, &time, me.is_some());
                self.loot_events.inventory_tick(&mut r, me.as_ref());
                self.vault_changes();
                let look = self.characters.live(&self.world, now, &mut self.profile)?;
                if let Some(l) = look {
                    // the base stats as they are now (the look's are from entering the map)
                    let now_base = me.as_ref().filter(|m| m.char_id == l.char_id).and_then(|m| m.base_stats_now());
                    if let Some(base) = now_base.or(l.base) {
                        let fame = self.characters.get(l.char_id).map_or(0, |c| c.fame);
                        let place = lg_world::map_name(self.world.map.as_ref());
                        self.levelling.seen(l.char_id, l.level, base, fame, &place, now);
                        if let Some(me) = me.as_ref().filter(|m| m.char_id == l.char_id) {
                            let items: Vec<i32> = (0..12u8)
                                .map(|i| lg_world::stats::INVENTORY_0 + i)
                                .chain((0..16u8).map(|i| lg_world::stats::BACKPACK_0 + i))
                                .filter_map(|t| me.value(t))
                                .collect();
                            let m = self.world.map.as_ref();
                            let place = dungeon_visits::is_dungeon(self.world.data(), m).then(|| lg_world::map_name(m));
                            self.levelling.carried(self.world.data(), l.char_id, &items, place.as_deref(), fame, now);
                        }
                    }
                    let c = upe_ctx!(self);
                    self.upe.seen(&c, l.char_id, l.level, &l.slots, l.enchants.as_ref(), l.base, l.first);
                }
                self.world.after_tick();
            }
            // TomatoData.vaultPacketUpdate: LootEvents first
            Decoded::VaultContent(v) => {
                let me = self.world.me().cloned();
                let mut r = records!(self, &time);
                self.loot_events.vault_packet(&mut r, v, me.as_ref());
                self.vault_changes();
                self.world.packet(p)?;
                self.events(now);
            }
            Decoded::InvSwap(s) => {
                self.world.packet(p)?;
                self.events(now);
                let me = self.world.me().cloned();
                let mut r = records!(self, &time);
                self.loot_events.inv_swap(&mut r, s, me.as_ref());
            }
            Decoded::InvResult(s) => {
                self.world.packet(p)?;
                self.events(now);
                let c = upe::Ctx { data: self.world.data(), zone: &self.zone, now };
                let ctx = holdings::Ctx { data: self.world.data(), now, time: &time };
                self.holdings.seed_once(&ctx, &self.characters.living());
                let mut r = loot_events::Records {
                    ctx,
                    characters: &mut self.characters,
                    collection: &mut self.collection,
                    holdings: &mut self.holdings,
                };
                self.loot_events.inv_result(&mut r, &mut self.upe, &c, &self.world, s);
                if s.result {
                    let sides = [
                        (s.slot_from.object_id, s.slot_from.slot_id, s.slot_from.object_type),
                        (s.slot_to.object_id, s.slot_to.slot_id, s.slot_to.object_type),
                    ];
                    self.note_other_object(&time, now, "move", &sides);
                }
            }
            // TomatoPacketCapture: the world, DungeonVisits, LootEvents for the UPE rules
            Decoded::UseItem(u) => {
                self.world.packet(p)?;
                self.events(now);
                self.dungeon_visits.item_used(&self.world.fight(), u, now);
                let me = self.world.me().cloned();
                // Java looks the container up (Holdings.get()) only for an item used from something else than you
                let lookup = me.as_ref().is_some_and(|m| u.slot_object.object_id != m.id);
                let c = upe::Ctx { data: self.world.data(), zone: &self.zone, now };
                let r = records!(self, &time, lookup);
                self.loot_events.item_used(&r, &mut self.upe, &c, me.as_ref(), u);
                // ItemCooldowns' listener, registered after the capture's
                self.cooldowns.used(u.slot_object.object_type, now);
                // your ability slot used: a ring firing on ability use starts its cooldown
                if me.as_ref().is_some_and(|m| u.slot_object.object_id == m.id && u.slot_object.slot_id == 1) {
                    self.cooldowns.ability_used(&self.world, now);
                }
                let fame = me.as_ref().and_then(|m| self.characters.get(m.char_id)).map_or(0, |c| c.fame);
                self.levelling.used(self.world.data(), u.slot_object.object_type, fame, now);
                let side = [(u.slot_object.object_id, u.slot_object.slot_id, u.slot_object.object_type)];
                self.note_other_object(&time, now, "used", &side);
            }
            Decoded::TradeDone(t) => {
                self.world.packet(p)?;
                self.events(now);
                if t.code == Some(lg_protocol::packets::TradeResult::Successful)
                    && let Some(me) = self.world.me()
                {
                    let name = self.world.display_name(me)?;
                    let cid = me.char_id;
                    let fame = self.characters.get(cid).map_or(0, |c| c.fame);
                    let partner = levelling::with_look(&self.world, self.upe.trade_partner());
                    self.levelling.traded(self.world.data(), cid, &self.upe.their_offered(), &partner, fame, now);
                    let c = upe_ctx!(self);
                    self.upe.traded(&c, cid, name.as_deref());
                }
            }
            // the world, DungeonVisits.died, then CharacterStore's listener
            Decoded::Death(d) => {
                // logged while the world still knows you: your last life, and an amulet Invulnerable still waiting
                self.amulet_saves.died(&self.world, now);
                self.world.packet(p)?;
                self.events(now);
                self.dungeon_visits.died(&self.world.fight(), &self.characters, &d.killed_by, now);
                self.characters.died(d.char_id, now);
            }
            // mission progress steps, for each game mode run whose character made them (Java `Missions.progressPacket`)
            Decoded::MissionProgress(m) => {
                let (started, going) = self.missions.progress_packet(&m.unknown_string);
                let playing = self.playing();
                if playing != 0 {
                    for k in &started {
                        self.upe.mission_step(k, playing, true, now);
                    }
                    for k in &going {
                        self.upe.mission_step(k, playing, false, now);
                    }
                }
            }
            // a mission claimed: its reward for the game mode run, then the missions fetched again
            Decoded::ClaimMission(c) => {
                let (key, rewards) = self.missions.claimed_mission(c.season_id, i32::from(c.mission_positional_idx));
                let playing = self.playing();
                self.upe.mission_claimed(self.world.data(), key.as_deref(), playing, &rewards, now);
                self.missions.asked = 0;
                self.missions.refetch_at = now + 3000;
            }
            Decoded::QuestFetchResponse(q) => {
                self.world.packet(p)?;
                self.events(now);
                self.tinkerer.received(&q.quests, now);
            }
            // ItemUse's listeners
            Decoded::ForgeRequest(f) => {
                let playing = self.playing();
                self.item_use.forge_request(self.world.data(), &self.loot_events, &mut self.upe, playing, f);
            }
            Decoded::ForgeResult(f) => {
                let playing = self.playing();
                let c = upe_ctx!(self);
                self.item_use.forge_result(&c, &mut self.collection, &mut self.upe, playing, f, &time);
            }
            Decoded::PetUpgradeRequest(f) => {
                self.item_use.pet_upgrade(self.world.data(), &self.loot_events, &mut self.collection, f, now, &time);
            }
            Decoded::InvDrop(f) => {
                self.item_use.dropped(self.world.data(), &self.loot_events, &mut self.collection, f, now, &time);
            }
            Decoded::BuyResult(b) => {
                if b.result == 0 {
                    self.upe.rewarded(now);
                }
            }
            Decoded::ClaimDailyRewardResponse(_)
            | Decoded::ChestRewardResult(_)
            | Decoded::ClaimBattlePassItem(_)
            | Decoded::ClaimBpMilestoneResult(_)
            | Decoded::RedeemExaltationReward(_) => self.upe.rewarded(now),
            Decoded::TradeStart(t) => loot_events::LootEvents::trade_start(&mut self.upe, t),
            Decoded::AcceptTrade(a) => self.upe.trade_offers(&a.client_offer, &a.partner_offer),
            Decoded::TradeAccepted(a) => self.upe.trade_offers(&a.client_offer, &a.partner_offer),
            Decoded::QuestRedeem(q) => {
                let slots: Vec<i32> = q.slots.iter().map(|s| s.slot_id).collect();
                let quest = self.tinkerer.quests.iter().find(|x| x.id == q.quest_id_string);
                let playing = self.playing();
                self.upe.quest_hand_in(
                    playing,
                    q.quest_id_int,
                    &slots,
                    quest.map(|x| x.rewards.as_slice()),
                    quest.is_some_and(|x| x.item_of_choice),
                );
            }
            Decoded::QuestRedeemResponse(q) => self.upe.quest_answer(q.ok, now),
            // TomatoData.updatePlayersPos: the way you walked, once you are known
            Decoded::Move(m) => {
                self.world.packet(p)?;
                self.events(now);
                if self.world.player.is_some() && !m.records.is_empty() {
                    let way: Vec<_> = m.records.iter().map(|r| r.pos).collect();
                    self.dungeon_visits.moved(&way, now);
                }
            }
            // TomatoData.text: AmuletSaves (MoonlightLog only logs texts)
            Decoded::Text(t) => {
                self.world.packet(p)?;
                self.events(now);
                self.amulet_saves.text(&self.world, &mut self.dungeon_visits, t, now);
                // in the guild hall: what the game says (its shooting range telling a test's start and end)
                if dps_history::is_guild_hall(self.world.map.as_ref()) && t.recipient.is_empty() {
                    crate::applog::line("range", &format!("text from {:?} ({}): {}", t.name, t.object_id, t.text));
                }
                // ChatGUI.updateChat (after the loot attribution)
                let me = match self.world.me() {
                    Some(e) => self.world.display_name(e)?,
                    None => None,
                };
                self.chat.text(me.as_deref(), &t.name, &t.recipient, &t.text, &hour_time(&time));
                if self.chat.blocked.iter().all(|b| !t.text.contains(b.as_str())) {
                    let channel = self.chat.lines.back().map_or(chat::Channel::Public, |l| l.channel);
                    self.heard.push(Heard::Chat { channel, from_me: me.as_deref() == Some(t.name.as_str()), text: t.text.clone() });
                }
            }
            // TomatoData.updateToken
            Decoded::Hello(h) => {
                self.world.packet(p)?;
                self.events(now);
                if self.players.root.is_some() {
                    // the fetches wait until it is known whose login it is
                    self.players.waiting = Some((h.access_token.clone(), now));
                    self.players.checked = 0;
                    self.players.stale = self.world.me().map(|m| m.id);
                } else {
                    self.hello(&h.access_token, now)?;
                }
            }
            // TomatoData.webRequest after setUserId: the Pet Yard and the Daily Quest Room ask for the list at once
            Decoded::CreateSuccess(_) => {
                self.world.packet(p)?;
                self.events(now);
                if self.world.map.as_ref().is_some_and(|m| m.display_name == "Pet Yard" || m.display_name == "Daily Quest Room") {
                    if self.web.background() {
                        if let Some(t) = self.token.clone() {
                            self.web_jobs.push((t, web::Job::CharList(web::Then::Nothing)));
                        }
                    } else {
                        self.char_list_request(now);
                    }
                }
            }
            Decoded::ExaltationUpdate(x) => {
                self.world.packet(p)?;
                self.events(now);
                self.exalt_update(x, now);
            }
            // TomatoData.notification: MoonlightLog first, then DungeonVisits (the world keeps the deaths)
            Decoded::Notification(n) => {
                self.world.packet(p)?;
                self.events(now);
                self.moonlight.notification(&self.world, &mut self.dungeon_visits, n, now);
                self.amulet_saves.notification(&self.world, &mut self.dungeon_visits, n, now);
                self.save_procs.notification(&self.world, &mut self.dungeon_visits, n, now);
                if dps_history::is_guild_hall(self.world.map.as_ref()) {
                    crate::applog::line(
                        "range",
                        &format!("notification {:?} from {}: {}", n.effect, n.object_id, n.message.as_deref().unwrap_or("")),
                    );
                }
                if n.effect == lg_protocol::packets::NotificationEffect::Victory {
                    self.dungeon_visits.victory();
                }
            }
            // TomatoPacketCapture: the trade sound
            Decoded::TradeRequested(_) => {
                self.world.packet(p)?;
                self.events(now);
                self.heard.push(Heard::Trade);
            }
            _ => {
                self.world.packet(p)?;
                self.events(now);
            }
        }
        Ok(())
    }

    /// Java `TomatoData.exaltUpdate`: the game's new progress for a class, against what Tomato has (else what was
    /// kept from earlier; nothing known: ignored).
    /// A move or a use that involves an object the app does not follow (not you, a vault chest or a loot bag; a
    /// pet's saddlebag, say): a journal line with what it is, to learn how the game shows it. Sides: object, slot,
    /// item.
    fn note_other_object(&mut self, time: &str, now: i64, what: &str, sides: &[(i32, i32, i32)]) {
        let Some(me) = self.world.me() else { return };
        let data = self.world.data();
        let mut foreign = false;
        let mut parts = Vec::new();
        for &(obj, slot, item) in sides {
            let item_name = if item < 1 { "empty".to_string() } else { data.object_name(item).unwrap_or("?").to_string() };
            let who = if obj == me.id {
                "you".to_string()
            } else if let Some(sec) = self.holdings.section(obj) {
                sec.clone()
            } else {
                let ty = self.world.entities.get(&obj).map(|e| e.object_type);
                if ty.is_some_and(|t| lg_gamedata::LOOT_BAGS.iter().any(|(id, _)| *id == t)) {
                    "a loot bag".to_string()
                } else {
                    foreign = true;
                    let o = ty.and_then(|t| data.object(t));
                    format!(
                        "object {obj} ({}, type {}, class {})",
                        o.map_or("unknown", |o| o.display.as_str()),
                        ty.map_or("?".to_string(), |t| t.to_string()),
                        o.map_or("?", |o| o.class.as_str())
                    )
                }
            };
            parts.push(format!("{who}, slot {slot} ({item_name})"));
        }
        if foreign {
            let ctx = holdings::Ctx { data: self.world.data(), now, time };
            self.holdings.note(&ctx, &format!("{what} with another object: {}", parts.join(" <-> ")));
        }
    }

    fn exalt_update(&mut self, x: &lg_protocol::packets::ExaltationUpdate, now: i64) {
        let cls = i32::from(x.obj_type);
        // the class's first report since the app started: compared with the saved numbers, it holds everything gained
        // while the app was off (several dungeons), so none of it goes to the dungeon you are in
        let catch_up = self.realm_exalts.get(&cls).cloned().flatten().is_none();
        let Some(before) = self.realm_exalts.get(&cls).cloned().flatten().or_else(|| self.exalts.progress(cls).cloned()) else { return };
        let update = vec![
            x.dexterity_progress,
            x.speed_progress,
            x.vitality_progress,
            x.wisdom_progress,
            x.defense_progress,
            x.attack_progress,
            x.mana_progress,
            x.health_progress,
        ];
        if before == update {
            return;
        }
        if !catch_up {
            self.dungeon_visits.exalt_progress(cls, &before, &update, now);
        }
        // the exaltations gained, to the character of the class played now
        if let Some(me) = self.world.me().filter(|m| !catch_up && m.object_type == cls && m.char_id > 0) {
            let (id, place) = (me.char_id, lg_world::map_name(self.world.map.as_ref()));
            let fame = self.characters.get(id).map_or(0, |c| c.fame);
            self.levelling.exalted(id, &before, &update, &place, fame, now);
        }
        self.realm_exalts.insert(cls, Some(update.clone()));
        self.exalts.update(&[(cls, update)], now);
        self.profile.track_exalts(&self.exalts.changes, now);
    }

    /// What the world told while it worked, in order.
    fn events(&mut self, now: i64) {
        let time = self.zone.local_date_time(now);
        for e in std::mem::take(&mut self.world.events) {
            match e {
                // setNewRealm: the visit's last hits, then clear() saves the run of the map left
                Event::Left(left) => {
                    let f = left.fight(self.world.data());
                    self.dungeon_visits.hits(&f, &self.characters, true, now);
                    if f.map.is_some_and(|m| dps_history::is_logged_dungeon(&m.display_name)) || dps_history::is_guild_hall(f.map) {
                        self.dps_history.record(&f, now);
                    }
                }
                Event::FoundYou(id) => {
                    crate::applog::line("game", &format!("Started in the middle of a map: found your character ({id})"));
                }
                Event::GuessCorrected => {
                    crate::applog::line("game", "Not a dungeon after all: the Nexus (its holiday decorations)");
                    self.dungeon_visits.current = None;
                    self.moonlight.entered("Nexus");
                }
                Event::Guessed => {
                    let (data, m) = (self.world.data(), self.world.map.as_ref());
                    if let Some(m) = m {
                        crate::applog::line("game", &format!("Started in the middle of a map: it is {} (by its enemies)", m.name));
                    }
                    self.dungeon_visits.entered_late(data, m, &self.characters, &self.dps_history, now);
                    let name = m.map_or(String::new(), |m| m.name.clone());
                    self.moonlight.entered(&name);
                }
                Event::MoonAdded { id, object_type } => self.moonlight.added(&self.world, &mut self.dungeon_visits, id, object_type, now),
                Event::MoonRemoved { id } => self.moonlight.removed(id),
                Event::NewObject { object_type } => {
                    // the Pick's ice sculpture appearing: its ability use went through
                    if object_type == item_cooldowns::PICK_SCULPTURE {
                        self.cooldowns.ability_used(&self.world, now);
                    }
                    self.heard.push(Heard::Object(object_type));
                }
                Event::YardPet { object_type, status } => self.pets.yard_pet(object_type, &status, now),
                Event::EnteredNexus => {
                    if self.characters.entered_nexus(now) {
                        self.fetch_char_list(now);
                    }
                }
                Event::MoonConditions { id, conditions } => {
                    self.moonlight.conditions(&self.world, &mut self.dungeon_visits, id, &conditions, now)
                }
                Event::Entered { vault, map } => {
                    self.cooldowns.reset();
                    let (data, m) = (self.world.data(), self.world.map.as_ref());
                    self.dungeon_visits.entered(data, m, &self.characters, &self.dps_history, now);
                    let name = m.map_or(String::new(), |m| m.name.clone());
                    self.moonlight.entered(&name);
                    let r = records!(self, &time);
                    r.holdings.entered(&r.ctx, vault);
                    self.upe.in_vault(vault);
                    self.upe.set_where(&map);
                }
                Event::PlayerStatus { char_id, pack, status, entering } => {
                    if char_id <= 0 {
                        continue;
                    }
                    let mut r = records!(self, &time);
                    self.loot_events.player_status(&mut r, char_id, pack, &status.stats, entering);
                }
                Event::ObjectStatus { id, status } => {
                    let mut r = records!(self, &time);
                    self.loot_events.object_status(&mut r, id, &status.stats);
                }
                Event::BagDropped { map, bag, seasonal } => {
                    let items: Vec<i32> = (0..8).map(|i| bag.value(lg_world::stats::INVENTORY_0 + i).unwrap_or(-1)).collect();
                    let enchants =
                        bag.text(lg_world::stats::UNIQUE_DATA).map_or_else(Vec::new, |t| t.split(',').map(str::to_string).collect());
                    let shown = self.loot_shown && self.world.me().is_some();
                    // shareable: a bag with an equippable the inventory tracks, an essence, a set token or an engraving
                    if items.iter().any(|id| self.world.data().items.item(*id).is_some_and(lg_gamedata::items::Item::is_shareable)) {
                        let me = self.world.me();
                        // your name as the damage tables have it (without the name stat's ",<id>" tail; the one
                        // kept when the game has not sent it yet), else the one saved
                        let who = me
                            .and_then(|m| lg_world::fight::name(self.world.data(), m).ok().flatten())
                            .map(|n| n.trim().to_string())
                            .filter(|n| !n.is_empty())
                            .or_else(|| self.characters.player_name.clone())
                            .unwrap_or_default();
                        // the character you play as it looks: its skin and dyes as the character card has them (kept
                        // as they were while an ability transforms you); else your class, undyed
                        let look = match self.characters.playing() {
                            Some(c) => (if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2),
                            None => me.map_or((0, 0, 0), |m| (m.object_type, 0, 0)),
                        };
                        let map_seed = self.world.map.as_ref().map_or(-1, |m| m.seed);
                        // the dungeon's loot so far, for sharing it all once you left
                        // (the same dungeon, by its seed, when the app started again inside it)
                        if let Some(start) = self.dungeon_visits.current.as_ref().map(|v| v.start) {
                            let same = |d: &discord::DungeonLoot| d.of(start) || (map_seed != -1 && d.map_seed == map_seed && d.map == map);
                            if !self.dungeon_loot.last().is_some_and(same) {
                                self.dungeon_loot.push(discord::DungeonLoot {
                                    start,
                                    map: map.clone(),
                                    map_seed,
                                    who: who.clone(),
                                    look,
                                    bags: Vec::new(),
                                    items: Vec::new(),
                                    visits: vec![start],
                                    shared: false,
                                });
                                let over = self.dungeon_loot.len().saturating_sub(DUNGEON_LOOT_KEPT);
                                self.dungeon_loot.drain(..over);
                            }
                            self.dungeon_loot_dirty = true;
                            let d = self.dungeon_loot.last_mut().expect("just pushed");
                            if !d.visits.contains(&start) {
                                d.visits.push(start);
                            }
                            match d.bags.iter_mut().find(|b| b.0 == bag.object_type) {
                                Some(b) => b.1 += 1,
                                None => d.bags.push((bag.object_type, 1)),
                            }
                            for (i, id) in items.iter().enumerate() {
                                if self.world.data().items.item(*id).is_some_and(lg_gamedata::items::Item::is_shareable) {
                                    d.items.push((*id, enchants.get(i).cloned().unwrap_or_default()));
                                    // more to share than was posted
                                    d.shared = false;
                                }
                            }
                        }
                        self.share_bag = Some(discord::ShareBag {
                            at: now,
                            id: bag.id,
                            map_seed,
                            pos: bag.pos.map(|p| (p.x, p.y)),
                            gone: false,
                            bag: bag.object_type,
                            items: items.clone(),
                            enchants: enchants.clone(),
                            map: map.clone(),
                            who,
                            look,
                            shared: false,
                        });
                    }
                    self.heard.push(Heard::Bag { object_type: bag.object_type, items, enchants, shown });
                    let mut r = records!(self, &time, false);
                    self.loot_events.bag_dropped(&mut r, &map, &bag, seasonal);
                }
            }
            self.vault_changes();
        }
        // the bag to share: only while it still lies there. Out of sight (you far from it) it may still: only gone
        // while you are near it, or once the map is left.
        const SIGHT: f32 = 12.0;
        if let Some(b) = self.share_bag.as_mut().filter(|b| !b.gone) {
            let seed = self.world.map.as_ref().map_or(-1, |m| m.seed);
            if seed != b.map_seed {
                b.gone = true;
            } else if let Some(e) = self.world.entities.get(&b.id).filter(|e| e.object_type == b.bag) {
                if let Some(p) = e.pos {
                    b.pos = Some((p.x, p.y));
                }
            } else {
                let me = self.world.me().and_then(|m| m.pos);
                let far = matches!((me, b.pos), (Some(m), Some((x, y))) if (m.x - x).hypot(m.y - y) > SIGHT);
                b.gone = !far;
            }
        }
    }

    /// The dungeon whose loot the Share overlay offers: the one you are in, with shareable loot not posted yet (all
    /// of it so far); none once you left it (Battles still shares it).
    pub fn dungeon_to_share(&self) -> Option<&discord::DungeonLoot> {
        let v = self.dungeon_visits.current.as_ref()?;
        self.dungeon_loot.last().filter(|d| !d.items.is_empty() && !d.shared && d.of(v.start))
    }

    /// The loot of the dungeon you are in, posted or not: the Share overlay keeps showing its bag while you stay.
    pub fn dungeon_here(&self) -> Option<&discord::DungeonLoot> {
        let v = self.dungeon_visits.current.as_ref()?;
        self.dungeon_loot.last().filter(|d| !d.items.is_empty() && d.of(v.start))
    }

    /// What the Share overlay posts: the dungeon's loot so far (its bags all in it), else a bag that dropped outside
    /// it (the realm's) while it still lies there. `sent`: posted already this session.
    pub fn share_offer(&self, now: i64, sent: impl Fn(i64) -> bool) -> Option<discord::ShareOffer<'_>> {
        let dungeon = self.dungeon_to_share().filter(|d| !sent(d.key()));
        let bag = self.share_bag.as_ref().filter(|b| b.ready(now) && !sent(b.at));
        match (bag, dungeon) {
            (Some(b), Some(d)) if b.map_seed != d.map_seed => Some(discord::ShareOffer::Bag(b)),
            (_, Some(d)) => Some(discord::ShareOffer::Dungeon(d)),
            (Some(b), None) => Some(discord::ShareOffer::Bag(b)),
            (None, None) => None,
        }
    }

    /// Everything, for the comparison with Java: the world, then the records.
    pub fn dump(&self) -> String {
        let mut s = self.world.dump();
        s.push_str(&self.characters.dump());
        s.push_str(&self.profile.dump());
        s.push_str(&self.collection.dump());
        s.push_str(&self.holdings.dump());
        s.push_str(&self.upe.dump());
        s.push_str(&self.exalts.dump());
        s.push_str(&self.dps_history.dump());
        s.push_str(&self.dungeon_visits.dump());
        s.push_str(&self.moonlight.dump());
        s.push_str(&self.amulet_saves.dump());
        s.push_str(&self.cooldowns.dump());
        s.push_str(&format!("vitals {}/{} at={}\n", self.vitals.mp, self.vitals.max_mp, self.vitals.at));
        s.push_str(&self.pets.dump());
        s.push_str(&self.login_dump());
        s.push_str(&self.missions.dump());
        s
    }
}
