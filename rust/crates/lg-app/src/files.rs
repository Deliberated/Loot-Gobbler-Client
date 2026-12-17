//! The app's own files, in the Java app's formats and names (so the folder is the Java app's): each written when
//! its record changed, as Java does (`save()`), as `new Gson().toJson(...)` writes it.

use crate::App;
use crate::gson_out::{self, Obj, array, ints};
use std::path::Path;

fn opt_double(d: Option<f64>) -> Option<String> {
    d.map(gson_out::double)
}

fn ints2(v: &[Vec<i32>]) -> String {
    array(v.iter().map(|x| ints(x)))
}

pub(crate) fn chars(c: &crate::characters::Characters) -> String {
    let mut o = Obj::new();
    for ch in c.all() {
        let samples = array(ch.samples.iter().map(|s| Obj::new().int("t", s.t).int("fame", s.fame).end()));
        let dungeons = ch.dungeons.as_ref().map(|d| gson_out::map(d.iter().map(|(k, v)| (k.clone(), Some(v.to_string())))));
        let v = Obj::new()
            .int("charId", ch.char_id)
            .int("classType", ch.class_type)
            .str("className", &ch.class_name)
            .int("skin", ch.skin)
            .int("tex1", ch.tex1)
            .int("tex2", ch.tex2)
            .int("petSkin", ch.pet_skin)
            .opt_str("petName", ch.pet_name.as_deref())
            .int("level", ch.level)
            .int("maxHp", ch.max_hp)
            .int("fame", ch.fame)
            .int("statsMaxed", ch.stats_maxed)
            .bool("seasonal", ch.seasonal)
            .bool("crucible", ch.crucible)
            .bool("ritual", ch.ritual)
            .bool("favorite", ch.favorite)
            .raw("crucibleLoot", opt_double(ch.crucible_loot))
            .raw("ritualLoot", opt_double(ch.ritual_loot))
            .int("lootDropUntil", ch.loot_drop_until)
            .int("lootTierUntil", ch.loot_tier_until)
            .int("favoriteAt", ch.favorite_at)
            .bool("backpack", ch.backpack)
            .bool("extender", ch.extender)
            .bool("alive", ch.alive)
            .opt_str("diedBy", ch.died_by.as_deref())
            .opt_str("account", ch.account.as_deref())
            .int("aliveAt", ch.alive_at)
            .int("lastPlayed", ch.last_played)
            .raw("baseStats", ch.base_stats.as_deref().map(ints))
            .raw("equipment", ch.equipment.as_deref().map(ints))
            .raw("enchants", ch.enchants.as_deref().map(ints))
            .raw("enchantIds", ch.enchant_ids.as_deref().map(ints2))
            .raw("slots", ch.slots.as_deref().map(ints))
            .raw("quickslots", ch.quickslots.as_deref().map(ints))
            .raw("slotEnchantIds", ch.slot_enchant_ids.as_deref().map(ints2))
            .raw("dungeons", dungeons)
            .raw("samples", Some(samples))
            .end();
        o = o.raw(&ch.char_id.to_string(), Some(v));
    }
    o.end()
}

fn seen(s: &crate::collection::Seen) -> String {
    Obj::new()
        .int("charId", s.char_id)
        .str("place", &s.place)
        .int("classType", s.class_type)
        .int("skin", s.skin)
        .int("tex1", s.tex1)
        .int("tex2", s.tex2)
        .bool("seasonal", s.seasonal)
        .end()
}

fn find(f: &crate::collection::Find) -> String {
    Obj::new()
        .str("time", &f.time)
        .int("at", f.at)
        .str("source", &f.source)
        .int("enchants", f.enchants)
        .str("where", &f.r#where)
        .str("bag", &f.bag)
        .raw("enchantIds", f.enchant_ids.as_deref().map(ints))
        .raw("seasonal", f.seasonal.map(|b| b.to_string()))
        .raw("seen", f.seen.as_ref().map(seen))
        .end()
}

pub(crate) fn collection(c: &crate::collection::Collection) -> String {
    let mut o = Obj::new();
    for (id, e) in c.all() {
        let v = Obj::new()
            .opt_str("first", e.first.as_deref())
            .opt_str("last", e.last.as_deref())
            .int("count", e.count)
            .raw("history", e.history.as_ref().map(|h| array(h.iter().map(find))))
            .end();
        o = o.raw(&id.to_string(), Some(v));
    }
    o.end()
}

impl App {
    /// Writes the files of the records that changed (Java: each record's `save()`), into `dir`.
    pub fn save_changed(&mut self, dir: &Path) -> std::io::Result<()> {
        // another player's records: in their own folder, and never synced
        let dir = &self.players.folder(dir);
        // the playbag follows the visits (and the runs judging them)
        self.playbag.refresh(&self.dungeon_visits, &self.dps_history, &self.characters, self.world.data());
        self.refresh_loot_roads();
        if self.players.other() {
            std::fs::create_dir_all(dir)?;
        } else {
            // what changed is still the sync's to upload
            for k in self.dirty_kinds() {
                if !self.unsynced.contains(&k) {
                    self.unsynced.push(k);
                }
            }
        }
        let write = |name: &str, text: String| -> std::io::Result<()> {
            // as Java: a temporary file moved over the old one
            let tmp = dir.join(format!("{name}.tmp"));
            std::fs::write(&tmp, text)?;
            std::fs::rename(&tmp, dir.join(name))
        };
        if std::mem::take(&mut self.characters.dirty) {
            write("characters.json", chars(&self.characters))?;
        }
        if std::mem::take(&mut self.server.guild.log.dirty) {
            write(crate::drop_log::FILE, self.server.guild.log.json())?;
        }
        if std::mem::take(&mut self.server.guild.caravan_dirty)
            && let Some(c) = &self.server.guild.caravan_saved
        {
            write(crate::drop_log::CARAVAN_FILE, c.clone())?;
        }
        if std::mem::take(&mut self.collection.dirty) {
            // the collection's Gson prints prettily
            write("collection.json", gson_out::pretty(&collection(&self.collection)))?;
        }
        if std::mem::take(&mut self.holdings.dirty) {
            // as it was at the last save
            let text = self.holdings.saved.take().unwrap_or_else(|| holdings_json(&self.holdings));
            write("holdings.json", text)?;
        }
        self.append_journal(dir)?;
        self.append_notes(dir)?;
        if std::mem::take(&mut self.profile.dirty) {
            write("profile.json", profile(&self.profile))?;
        }
        if std::mem::take(&mut self.upe.dirty) {
            write("upe.json", upe(&mut self.upe))?;
        }
        if std::mem::take(&mut self.resources.dirty) {
            write("resources.json", self.resources.json())?;
        }
        if std::mem::take(&mut self.playbag.dirty) {
            write(crate::playbag::FILE, self.playbag.json())?;
        }
        if std::mem::take(&mut self.dungeon_stats_others_dirty) {
            write(crate::shared_logs::OTHERS_FILE, crate::shared_logs::others_json(&self.world.dungeon_stats.others))?;
        }
        if std::mem::take(&mut self.dungeon_loot_dirty) {
            write(crate::discord::DUNGEON_LOOT_FILE, crate::discord::dungeon_loot_json(&self.dungeon_loot))?;
        }
        if std::mem::take(&mut self.saddlebag_log.dirty) {
            write("saddlebag-log.json", self.saddlebag_log.json())?;
        }
        if std::mem::take(&mut self.dps_history.dirty) {
            write("dps_history.json", runs(&self.dps_history))?;
        }
        if std::mem::take(&mut self.dungeon_visits.dirty) {
            write("dungeon_visits.json", visits(&self.dungeon_visits))?;
        }
        if std::mem::take(&mut self.exalts.dirty) {
            let progress = gson_out::map(self.exalts.progress.iter().map(|(k, v)| (k.to_string(), Some(ints(v)))));
            write("exalts.json", progress)?;
            write("exalt_changes.json", array(self.exalts.changes.iter().map(exalt_change)))?;
        }
        if std::mem::take(&mut self.collection.owners_dirty) {
            let lines: String = self.collection.owners.iter().map(|(i, at, c)| format!("{i},{at},{c}{LINE_END}")).collect();
            write(crate::collection::OWNERS_FILE, lines)?;
        }
        if std::mem::take(&mut self.collection.forges_dirty) {
            let lines: String = self.collection.forges.iter().map(|f| format!("{}{LINE_END}", f.line())).collect();
            write(crate::collection::FORGES_FILE, lines)?;
        }
        if std::mem::take(&mut self.levelling.dirty) {
            write(crate::levelling::FILE, self.levelling.lines(LINE_END))?;
        }
        if std::mem::take(&mut self.amulet_saves.dirty) {
            write("amulet_saves.json", amulet(&self.amulet_saves))?;
        }
        if std::mem::take(&mut self.pets.dirty) {
            write("pets.json", pets(&self.pets))?;
        }
        if std::mem::take(&mut self.tinkerer.dirty) {
            write("tinkerer-quests.json", tinkerer(&self.tinkerer))?;
        }
        if let Some(raw) = self.friends.raw.take() {
            std::fs::write(dir.join("friends-list.xml"), raw)?; // the last answer as it came
        }
        if std::mem::take(&mut self.friends.dirty) {
            let lines: String = self.friends.names.iter().map(|n| format!("{n}{LINE_END}")).collect();
            std::fs::write(dir.join("friends.txt"), lines)?;
        }
        if std::mem::take(&mut self.missions.dirty) {
            if let Some(s) = &self.missions.seasons_file {
                std::fs::write(dir.join("missions-seasons.json"), s)?;
            }
            if let Some(p) = &self.missions.player_file {
                std::fs::write(dir.join("missions-player.xml"), p)?;
            }
        }
        if std::mem::take(&mut self.world.dungeon_stats.dirty) {
            std::fs::write(dir.join("dungeon.stats"), dungeon_stats(&self.world.dungeon_stats))?;
        }
        if std::mem::take(&mut self.characters.saved_list_dirty)
            && let Some(x) = &self.characters.saved_list
        {
            std::fs::write(dir.join("char-list.xml"), x)?;
        }
        Ok(())
    }
}

impl App {
    /// Taking over the Java app's folder: every file it had is written into the app's own folder (a full copy, in the
    /// same formats), the journal's history included.
    pub fn copy_from_java(&mut self, java_dir: &Path) {
        let has = |name: &str| java_dir.join(name).exists();
        self.characters.dirty |= has("characters.json");
        self.collection.dirty |= has("collection.json");
        self.holdings.dirty |= has("holdings.json");
        if has("holdings-journal.txt") {
            self.holdings.journal_written = 0;
        }
        self.profile.dirty |= has("profile.json");
        self.upe.dirty |= has("upe.json");
        self.dps_history.dirty |= has("dps_history.json");
        self.dungeon_visits.dirty |= has("dungeon_visits.json");
        self.exalts.dirty |= has("exalts.json");
        self.amulet_saves.dirty |= has("amulet_saves.json");
        self.pets.dirty |= has("pets.json");
        self.tinkerer.dirty |= has("tinkerer-quests.json");
        self.friends.dirty |= has("friends.txt");
        self.missions.dirty |= has("missions-seasons.json") || has("missions-player.xml");
        self.world.dungeon_stats.dirty |= has("dungeon.stats");
        self.characters.saved_list_dirty |= has("char-list.xml");
    }

    /// The battle passes' pictures the Java app downloaded (`season-art`), copied into the app's own folder.
    pub fn copy_season_art(java_dir: &Path, own: &Path) {
        let Ok(files) = std::fs::read_dir(java_dir.join("season-art")) else { return };
        let to = own.join("season-art");
        if std::fs::create_dir_all(&to).is_err() {
            return;
        }
        for f in files.flatten() {
            let target = to.join(f.file_name());
            if !target.exists() {
                let _ = std::fs::copy(f.path(), target);
            }
        }
    }

    /// The holdings journal's new lines, appended as Java appends each (the file moved aside past 2 MB).
    fn append_journal(&mut self, dir: &Path) -> std::io::Result<()> {
        use std::io::Write as _;
        let h = &mut self.holdings;
        if h.journal_written >= h.journal.len() {
            return Ok(());
        }
        let path = dir.join("holdings-journal.txt");
        for line in &h.journal[h.journal_written..] {
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
                std::fs::rename(&path, dir.join("holdings-journal.old.txt"))?;
            }
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
            write!(f, "{line}{LINE_END}")?;
        }
        h.journal_written = h.journal.len();
        Ok(())
    }
}

impl App {
    /// The new lines of what the app does not follow yet (this app's own file; Java has none), appended.
    fn append_notes(&mut self, dir: &Path) -> std::io::Result<()> {
        use std::io::Write as _;
        let h = &mut self.holdings;
        if h.notes_written >= h.notes.len() {
            return Ok(());
        }
        let path = dir.join("other-objects.txt");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
            std::fs::rename(&path, dir.join("other-objects.old.txt"))?;
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
        for line in &h.notes[h.notes_written..] {
            write!(f, "{line}{LINE_END}")?;
        }
        h.notes_written = h.notes.len();
        Ok(())
    }
}

/// The keys of a map in the order Java's `HashMap` would have them put: those already noted, then new ones (in
/// ascending order: those first put between two saves, which Java orders by when they were put).
pub(crate) fn note_keys<K: Clone + Ord + PartialEq>(order: &mut Vec<K>, present: impl Iterator<Item = K>) {
    let mut present: Vec<K> = present.collect();
    present.sort();
    order.retain(|k| present.contains(k));
    for k in present {
        if !order.contains(&k) {
            order.push(k);
        }
    }
}

pub(crate) fn exalt_change(c: &crate::exalt_store::Change) -> String {
    Obj::new().int("t", c.t).int("classType", c.class_type).int("stat", c.stat).int("before", c.before).int("after", c.after).end()
}

pub(crate) fn profile(p: &crate::profile::Profile) -> String {
    Obj::new()
        .str("ign", &p.ign)
        .str("guild", &p.guild)
        .int("guildRank", p.guild_rank)
        .int("updatedAt", p.updated_at)
        .raw("lookAt", (p.look_at > 0).then(|| p.look_at.to_string()))
        .raw("balloon", p.balloon.map(|b| b.to_string()))
        .raw("tether", p.tether.map(|b| b.to_string()))
        .raw("paint", p.paint.map(|b| b.to_string()))
        .raw("wheels", p.wheels.map(|b| b.to_string()))
        .raw(
            "looks",
            (!p.looks.is_empty()).then(|| {
                let mut o = Obj::new();
                for (season, l) in &p.looks {
                    let look = Obj::new()
                        .raw("balloon", l.balloon.map(|b| b.to_string()))
                        .raw("tether", l.tether.map(|t| t.to_string()))
                        .raw("paint", l.paint.map(|t| t.to_string()))
                        .raw("wheels", l.wheels.map(|t| t.to_string()))
                        .end();
                    o = o.raw(season, Some(look));
                }
                o.end()
            }),
        )
        .raw("stSetsDone", p.st_sets_done.as_deref().map(gson_out::longs))
        .raw("exaltChanges", p.exalt_changes.as_ref().map(|c| array(c.iter().map(exalt_change))))
        .end()
}

pub(crate) fn runs(h: &crate::dps_history::DpsHistory) -> String {
    array(h.runs.iter().map(|r| {
        let bosses = array(r.bosses.iter().map(|b| {
            let players = array(b.players.iter().map(|p| {
                Obj::new()
                    .str("name", &p.name)
                    .int("classType", p.class_type)
                    .int("damage", p.damage)
                    .int("taken", p.taken)
                    .raw("hits", p.hits.map(|h| h.to_string()))
                    .bool("died", p.died)
                    .bool("me", p.me)
                    .opt_str("guild", p.guild.as_deref())
                    .int("skin", p.skin)
                    .int("tex1", p.tex1)
                    .int("tex2", p.tex2)
                    .end()
            }));
            Obj::new()
                .opt_str("name", b.name.as_deref())
                .int("id", b.id)
                .int("objectType", b.object_type)
                .raw("loadout", b.loadout.map(|l| ints(&l)))
                .int("maxHp", b.max_hp)
                .int("endHp", b.end_hp)
                .int("fightMs", b.fight_ms)
                .int("fightStart", b.fight_start)
                .raw("players", Some(players))
                .end()
        }));
        Obj::new()
            .str("dungeon", &r.dungeon)
            .int("start", r.start)
            .int("durationMs", r.duration_ms)
            .bool("guildHall", r.guild_hall)
            .bool("hidden", r.hidden)
            .raw("bosses", Some(bosses))
            .end()
    }))
}

fn visits(d: &crate::dungeon_visits::DungeonVisits) -> String {
    array(d.visits.iter().map(visit))
}

/// One visit, as Gson writes it.
pub(crate) fn visit(v: &crate::dungeon_visits::Visit) -> String {
    {
        let exalts =
            array(v.exalts.iter().map(|e| {
                Obj::new().int("classType", e.class_type).int("stat", e.stat).int("before", e.before).int("after", e.after).end()
            }));
        let phases = array(v.mv_phases.iter().map(|p| {
            Obj::new()
                .int("boss", p.boss)
                .str("title", &p.title)
                .int("startMs", p.start_ms)
                .int("durationMs", p.duration_ms)
                .bool("lantern", p.lantern)
                .int("lanternMs", p.lantern_ms)
                .int("rangeMs", p.range_ms)
                .int("nearMs", p.near_ms)
                .int("flames", p.flames)
                .int("beats", p.beats)
                .int("beatsMax", p.beats_max)
                .end()
        }));
        let look = v.look.as_ref().map(|l| {
            Obj::new()
                .str("player", &l.player)
                .int("classType", l.class_type)
                .int("skin", l.skin)
                .int("tex1", l.tex1)
                .int("tex2", l.tex2)
                .end()
        });
        Obj::new()
            .str("dungeon", &v.dungeon)
            .int("start", v.start)
            .int("durationMs", v.duration_ms)
            .int("runStart", v.run_start)
            .bool("late", v.late)
            .bool("hidden", v.hidden)
            .raw("completed", v.completed.map(|b| b.to_string()))
            .raw("exalts", Some(exalts))
            .raw("hitTime", Some(ints(&v.hit_time)))
            .raw("hitDamage", Some(ints(&v.hit_damage)))
            .raw("hitEnemy", Some(ints(&v.hit_enemy)))
            .int("maxHp", v.max_hp)
            .raw("dealt", Some(ints(&v.dealt)))
            .int("lanternActiveMs", v.lantern_active_ms)
            .int("lanternRangeMs", v.lantern_range_ms)
            .int("lanternNearMs", v.lantern_near_ms)
            .raw("amuletSaves", Some(ints(&v.amulet_saves)))
            .raw("procItem", (!v.proc_item.is_empty()).then(|| ints(&v.proc_item)))
            .raw("procTime", (!v.proc_time.is_empty()).then(|| ints(&v.proc_time)))
            .raw("quickItem", Some(ints(&v.quick_item)))
            .raw("quickTime", Some(ints(&v.quick_time)))
            .int("diedAt", v.died_at)
            .opt_str("killedBy", v.killed_by.as_deref())
            .raw("moved", Some(ints(&v.moved)))
            .raw("mvPhases", Some(phases))
            .bool("judged", v.judged)
            .bool("victory", v.victory)
            .raw("look", look)
            .raw("modifiers", (!v.modifiers.is_empty()).then(|| array(v.modifiers.iter().map(|m| crate::gson_out::string(m)))))
            .end()
    }
}

pub(crate) fn amulet(a: &crate::amulet_saves::AmuletSaves) -> String {
    array(a.saves.iter().map(|s| {
        Obj::new()
            .int("t", s.t)
            .int("charId", s.char_id)
            .str("amulet", &s.amulet)
            .str("dungeon", &s.dungeon)
            .str("message", &s.message)
            .bool("removed", s.removed)
            .end()
    }))
}

pub(crate) fn pets(p: &crate::pet_store::PetStore) -> String {
    let bag = |b: &crate::pet_store::Saddlebag| {
        Obj::new().raw("items", Some(ints(&b.items))).raw("enchantIds", Some(ints2(&b.enchant_ids))).end()
    };
    gson_out::map(p.pets.iter().map(|(k, p)| {
        let abilities =
            array(p.abilities.iter().map(|a| Obj::new().int("type", a.kind).int("power", a.power).int("points", a.points).end()));
        let v = Obj::new()
            .int("instanceId", p.instance_id)
            .str("name", &p.name)
            .int("type", p.kind)
            .int("skin", p.skin)
            .int("rarity", p.rarity)
            .int("maxPower", p.max_power)
            .raw("abilities", Some(abilities))
            .raw("saddlebag", p.saddlebag.as_ref().map(bag))
            .raw("seasonalSaddlebag", p.seasonal_saddlebag.as_ref().map(bag))
            .int("lastSeen", p.last_seen)
            .end();
        (k.to_string(), Some(v))
    }))
}

fn tinkerer(t: &crate::tinkerer::Tinkerer) -> String {
    array(t.quests.iter().map(|q| {
        Obj::new()
            .str("id", &q.id)
            .str("name", &q.name)
            .str("description", &q.description)
            .str("expiration", &q.expiration)
            .int("category", q.category)
            .raw("requirements", Some(ints(&q.requirements)))
            .raw("rewards", Some(ints(&q.rewards)))
            .bool("completed", q.completed)
            .bool("itemOfChoice", q.item_of_choice)
            .bool("repeatable", q.repeatable)
            .end()
    }))
}

pub(crate) fn dungeon_stats(d: &lg_world::loot::DungeonStats) -> String {
    let info = |name: &str, i: &lg_world::loot::DungeonInfo| {
        let damaged = gson_out::map(i.damaged.iter().map(|(k, v)| (k.to_string(), Some(v.to_string()))));
        let loot = gson_out::map(i.loot.iter().map(|(k, l)| {
            let list = gson_out::map(l.iter().map(|(a, b)| (a.to_string(), Some(b.to_string()))));
            (k.to_string(), Some(Obj::new().raw("lootList", Some(list)).end()))
        }));
        Obj::new()
            .str("name", name)
            .int("enteredDungeon", i.entered)
            .int("totalTime", i.total_time_ms)
            .raw("entityDamaged", Some(damaged))
            .raw("entityLoot", Some(loot))
            .end()
    };
    let data = gson_out::map(d.data.iter().map(|(k, i)| (k.clone(), Some(info(k, i)))));
    let current = d.info.as_ref().and_then(|n| d.data.get(n).map(|i| info(n, i)));
    Obj::new().raw("data", Some(data)).raw("info", current).end()
}

fn slot(s: &crate::holdings::Slot) -> String {
    Obj::new().int("item", s.item).raw("enchantIds", s.enchant_ids.as_deref().map(ints)).end()
}

pub(crate) fn holdings_json(h: &crate::holdings::Holdings) -> String {
    let places = gson_out::map(h.java_place_order().into_iter().map(|k| {
        let p = &h.places[&k];
        let sections = gson_out::map(p.sections.iter().map(|(n, s)| (n.clone(), Some(array(s.iter().map(slot))))));
        let v = Obj::new().raw("sections", Some(sections)).int("seenAt", p.seen_at).opt_str("source", p.source.as_deref()).end();
        (k, Some(v))
    }));
    let order = if h.gone_linked { h.gone_keys.clone() } else { lg_world::fight::java_order_after(&h.gone_ops) };
    let gone = gson_out::map(order.into_iter().filter(|k| h.gone.contains_key(k)).map(|k| {
        let t = h.gone[&k];
        (k, Some(t.to_string()))
    }));
    Obj::new().int("version", 1).raw("places", Some(places)).raw("gone", Some(gone)).end()
}

pub(crate) fn upe(u: &mut crate::upe::Upe) -> String {
    note_keys(&mut u.run_keys, u.runs.keys().copied());
    note_keys(&mut u.mission_keys, u.missions.keys().cloned());
    let titem = |t: &crate::upe::TradeItem| {
        Obj::new().int("item", t.item).raw("enchants", t.enchants.as_deref().map(ints)).bool("clean", t.clean).end()
    };
    let run_order = if u.runs_linked { u.run_keys.clone() } else { lg_world::fight::java_hash_order(&u.run_keys) };
    let runs = gson_out::map(run_order.into_iter().map(|id| {
        let r = &u.runs[&id];
        let gathered = array(r.gathered.iter().map(|g| {
            Obj::new()
                .int("item", g.item)
                .raw("enchants", g.enchants.as_deref().map(ints))
                .int("at", g.at)
                .str("how", &g.how)
                .str("where", &g.r#where)
                .end()
        }));
        let trades = array(r.trades.iter().map(|t| {
            Obj::new()
                .int("at", t.at)
                .int("charId", t.char_id)
                .str("me", &t.me)
                .str("partner", &t.partner)
                .str("mode", &t.mode)
                .bool("standing", t.standing)
                .raw("gave", Some(array(t.gave.iter().map(titem))))
                .raw("got", Some(array(t.got.iter().map(titem))))
                .str("status", &t.status)
                .opt_str("why", t.why.as_deref())
                .end()
        }));
        let v = Obj::new()
            .int("charId", r.char_id)
            .str("mode", &r.mode)
            .bool("fresh", r.fresh)
            .bool("marked", r.marked)
            .int("markedAt", r.marked_at)
            .opt_str("broken", r.broken.as_deref())
            .int("brokenAt", r.broken_at)
            .raw("notes", Some(array(r.notes.iter().map(|n| gson_out::string(n)))))
            .int("lastSeen", r.last_seen)
            .raw("items", Some(ints(&r.items)))
            .raw("enchants", Some(array(r.enchants.iter().map(|e| e.as_deref().map_or("null".into(), ints)))))
            .raw("origin", Some(array(r.origin.iter().map(|o| gson_out::string(o)))))
            .raw("since", Some(gson_out::longs(&r.since)))
            .int("level", r.level)
            .raw("baseStats", r.base_stats.map(|b| ints(&b)))
            .raw("allowed", Some(ints2(&r.allowed)))
            .raw("gathered", Some(gathered))
            .bool("guildLocked", r.guild_locked)
            .raw("trades", Some(trades))
            .raw("t0Start", r.t0_start.map(|b| b.to_string()))
            .bool("pet", r.pet)
            .bool("noPet", r.no_pet)
            .raw("palette", (!r.palette.is_empty()).then(|| ints(&r.palette)))
            .end();
        (id.to_string(), Some(v))
    }));
    let left = array(u.left.iter().map(|l| {
        Obj::new()
            .int("item", l.item)
            .raw("enchants", Some(ints(&l.enchants)))
            .int("from", l.from)
            .int("to", l.to)
            .str("vault", &l.vault)
            .end()
    }));
    let keys: Vec<(String, i32)> = u.mission_keys.iter().map(|k| (k.clone(), lg_world::fight::java_string_hash(k))).collect();
    let mission_order = if u.runs_linked { u.mission_keys.clone() } else { lg_world::fight::java_order(&keys, false) };
    let missions = gson_out::map(mission_order.into_iter().map(|k| {
        let m = &u.missions[&k];
        (
            k,
            Some(
                Obj::new()
                    .int("charId", m.char_id)
                    .bool("fromZero", m.from_zero)
                    .bool("clean", m.clean)
                    .int("startedAt", m.started_at)
                    .end(),
            ),
        )
    }));
    Obj::new().int("version", 1).raw("runs", Some(runs)).raw("left", Some(left)).raw("missions", Some(missions)).end()
}

/// Java's line ends, as `System.lineSeparator()`.
pub const LINE_END: &str = if cfg!(windows) { "\r\n" } else { "\n" };

/// The files the app keeps; one of them in a folder means the folder holds the app's data.
pub const KEPT: [&str; 17] = [
    "characters.json",
    "collection.json",
    "holdings.json",
    "holdings-journal.txt",
    "profile.json",
    "upe.json",
    "dps_history.json",
    "dungeon_visits.json",
    "exalts.json",
    "exalt_changes.json",
    "amulet_saves.json",
    "pets.json",
    "tinkerer-quests.json",
    "friends.txt",
    "missions-seasons.json",
    "missions-player.xml",
    "dungeon.stats",
];

/// The app's own folder: next to the program, as the Java app keeps its files next to itself.
pub fn own_folder() -> std::io::Result<std::path::PathBuf> {
    let exe = std::env::current_exe()?;
    let dir = exe.parent().map_or_else(|| std::path::PathBuf::from("."), Path::to_path_buf);
    // Java `Launcher.dataDir`: an installed package (rpm) lives in /opt, which the user can't write to: its data goes
    // to ~/.local/share/LootGobbler instead (the portable folder keeps it next to the program)
    if cfg!(target_os = "linux") && !writable(&dir) {
        let base = match std::env::var("XDG_DATA_HOME") {
            Ok(x) if x.starts_with('/') => std::path::PathBuf::from(x),
            _ => std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local").join("share"),
        };
        let own = base.join("LootGobbler");
        std::fs::create_dir_all(&own)?;
        return Ok(own);
    }
    Ok(dir)
}

/// Whether files can be made in a folder (a probe file, made and removed).
fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".lg-write-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The Newcomer's Guide's progress in the settings: this app's guide is its own, so the Java app's (finished there,
/// or stopped at a step) is not taken over and the guide starts on the first start here.
const JAVA_GUIDE_KEYS: [&str; 4] = ["guideActive", "guideStep", "guideQuickChosen", "guideDoneVersion"];

/// On a first start (no data in the own folder yet) the Java app's settings (`realmShark.properties`) copied
/// over before anything else reads them, all but the guide's progress. True if copied.
pub fn take_over_settings(own: &Path, java: &Path) -> std::io::Result<bool> {
    let (from, to) = (java.join(crate::properties::FILE), own.join(crate::properties::FILE));
    if holds_data(own) || to.exists() || !from.is_file() {
        return Ok(false);
    }
    let text = std::fs::read(&from)?;
    std::fs::write(to, without_guide(&String::from_utf8_lossy(&text)))?;
    Ok(true)
}

/// The settings text without the lines of the guide's keys (`key=value`, `key: value` or `key value`).
fn without_guide(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let key = line.trim_start().split(['=', ':', ' ', '\t', '\r', '\n']).next().unwrap_or("");
        if !JAVA_GUIDE_KEYS.contains(&key) {
            out.push_str(line);
        }
    }
    out
}

/// Whether a folder holds the app's data.
pub fn holds_data(dir: &Path) -> bool {
    KEPT.iter().any(|f| dir.join(f).exists())
}

impl App {
    /// The app on starting: its own folder's data; on a first start (nothing there yet) the Java app's folder taken
    /// over (read only) and written into its own at once. Nothing at all: a new app.
    pub fn start(world: lg_world::World, now: i64, own: &Path, java: Option<&Path>) -> std::io::Result<App> {
        // the battle passes' pictures the Java app has and this one not yet
        if let Some(j) = java {
            App::copy_season_art(j, own);
        }
        if holds_data(own) {
            let mut app = App::importing(world, now, Some(own));
            app.players_from(own);
            return Ok(app);
        }
        let Some(java) = java.filter(|j| holds_data(j)) else {
            let mut app = App::importing(world, now, None);
            app.players_from(own);
            app.save_changed(own)?;
            return Ok(app);
        };
        let mut app = App::importing(world, now, Some(java));
        app.copy_from_java(java);
        app.players_from(own);
        app.save_changed(own)?;
        Ok(app)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_start_takes_the_java_folder_over() {
        let base = std::env::temp_dir().join(format!("lg-files-{}", std::process::id()));
        let (java, own) = (base.join("java"), base.join("own"));
        std::fs::create_dir_all(&java).unwrap();
        std::fs::create_dir_all(&own).unwrap();
        let chars = r#"{"7":{"charId":7,"classType":768,"className":"Rogue","skin":0,"tex1":0,"tex2":0,"petSkin":0,"level":20,"maxHp":0,"fame":5,"statsMaxed":0,"seasonal":false,"crucible":false,"ritual":false,"favorite":false,"lootDropUntil":0,"lootTierUntil":0,"favoriteAt":0,"backpack":false,"extender":false,"alive":true,"aliveAt":0,"lastPlayed":0,"samples":[]}}"#;
        std::fs::write(java.join("characters.json"), chars).unwrap();
        std::fs::write(java.join("holdings-journal.txt"), "line one\n").unwrap();
        let world = || lg_world::World::new(lg_gamedata::GameData::default());
        let app = App::start(world(), 0, &own, Some(&java)).unwrap();
        assert!(app.characters.get(7).is_some());
        assert_eq!(std::fs::read_to_string(own.join("characters.json")).unwrap(), chars, "the same file, byte for byte");
        assert_eq!(std::fs::read_to_string(own.join("holdings-journal.txt")).unwrap(), format!("line one{LINE_END}"));
        // the next start reads its own folder; the Java folder is left as it was
        std::fs::write(java.join("characters.json"), "{}").unwrap();
        let again = App::start(world(), 0, &own, Some(&java)).unwrap();
        assert!(again.characters.get(7).is_some());
        assert_eq!(std::fs::read_to_string(own.join("holdings-journal.txt")).unwrap(), format!("line one{LINE_END}"), "not copied twice");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn java_settings_without_the_guide() {
        let java = "#Realm shark properties
welcomeShown=true
guideDoneVersion=2
guideActive=false
guideStep: 4
logging=true
guideQuickChosen=true
";
        assert_eq!(
            super::without_guide(java),
            "#Realm shark properties
welcomeShown=true
logging=true
"
        );
        // a key that only starts like one of them stays
        assert_eq!(
            super::without_guide(
                "guideDoneVersionOld=1
"
            ),
            "guideDoneVersionOld=1
"
        );
    }
}
