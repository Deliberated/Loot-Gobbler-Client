//! Your player profile (Java: `lootgobbler.PlayerProfile`): name, guild and rank, for the Loot Gobbler server.

/// How your loot caravan looks in one season: the balloon's colours and tether (more to come: the wagon's paint...).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Look {
    pub balloon: Option<i32>,
    pub tether: Option<i32>,
    /// The wagon's paint (0-5); None: the first (oak).
    pub paint: Option<i32>,
    /// The wagon's wheels (0-3); None: the first (four spokes).
    pub wheels: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    pub ign: String,
    /// "" = not in a guild (or not seen yet).
    pub guild: String,
    /// The game's value: 0 initiate, 10 member, 20 officer, 30 leader, 40 founder.
    pub guild_rank: i32,
    pub updated_at: i64,
    /// When each completed ST set was completed (from the collection); None until counted.
    pub st_sets_done: Option<Vec<i64>>,
    /// The exaltation changes of the last week (copied from the exalts record); None until copied.
    pub exalt_changes: Option<Vec<crate::exalt_store::Change>>,
    /// The colours picked for your loot caravan balloon: the middle one (0-8 of the palette) and, from 9 up, the
    /// sides' too (middle + 9 * (side + 1)); None: the first.
    pub balloon: Option<i32>,
    /// How your balloon is tied to your wagon (0-4); None: the first (two ropes).
    pub tether: Option<i32>,
    /// Your wagon's paint (0-5); None: the first (oak).
    pub paint: Option<i32>,
    /// Your wagon's wheels (0-3); None: the first (four spokes).
    pub wheels: Option<i32>,
    /// Your caravan's look in each season (by the game's season id), kept: a new season starts with the latest one's
    /// look, and changing it then changes only the new season's (the earlier ones stay, for their library).
    /// `balloon` and `tether` are the current season's.
    pub looks: std::collections::BTreeMap<String, Look>,
    /// When the caravan's look (balloon, tether, paint, wheels, `looks`) was last picked (ms; 0 never): synced on its
    /// own, so a profile from another PC that is newer for something else does not take back a look picked here.
    pub look_at: i64,
    /// The season running now (its id), "" while not known: not saved.
    pub season: String,
    /// Set when the file should be written.
    pub dirty: bool,
}

impl Profile {
    /// What the Java app kept (`profile.json`), read only. Unreadable: the default.
    pub fn import(dir: &std::path::Path) -> Profile {
        std::fs::read_to_string(dir.join("profile.json")).ok().and_then(|t| Profile::parse(&t)).flatten().unwrap_or_default()
    }

    /// Gson reading `Data`: None where it throws, Some(None) for null.
    fn parse(text: &str) -> Option<Option<Profile>> {
        use crate::gson;
        use lg_world::json::Json;
        let v = lg_world::json::parse(text).ok()?;
        let read = || -> Option<Profile> {
            if v == Json::Null {
                return None;
            }
            let Json::Object(_) = v else { return None };
            let mut p = Profile::default();
            if let Some(x) = gson::string(v.get("ign")).ok()? {
                p.ign = x.unwrap_or_default();
            }
            if let Some(x) = gson::string(v.get("guild")).ok()? {
                p.guild = x.unwrap_or_default();
            }
            if let Some(x) = gson::int(v.get("guildRank")).ok()? {
                p.guild_rank = x;
            }
            if let Some(x) = gson::long(v.get("updatedAt")).ok()? {
                p.updated_at = x;
            }
            p.look_at = gson::long(v.get("lookAt")).ok().flatten().unwrap_or(0);
            p.balloon = gson::int(v.get("balloon")).ok().flatten();
            p.tether = gson::int(v.get("tether")).ok().flatten();
            p.paint = gson::int(v.get("paint")).ok().flatten();
            p.wheels = gson::int(v.get("wheels")).ok().flatten();
            if let Some(Json::Object(seasons)) = v.get("looks") {
                for (k, l) in seasons {
                    let look = Look {
                        balloon: gson::int(l.get("balloon")).ok().flatten(),
                        tether: gson::int(l.get("tether")).ok().flatten(),
                        paint: gson::int(l.get("paint")).ok().flatten(),
                        wheels: gson::int(l.get("wheels")).ok().flatten(),
                    };
                    p.looks.insert(k.clone(), look);
                }
            }
            p.st_sets_done = match v.get("stSetsDone") {
                None | Some(Json::Null) => None,
                Some(Json::Array(a)) => Some(a.iter().map(|x| gson::long(Some(x)).ok().flatten()).collect::<Option<Vec<_>>>()?),
                Some(_) => return None,
            };
            p.exalt_changes = match v.get("exaltChanges") {
                None | Some(Json::Null) => None,
                Some(c) => Some(crate::exalt_store::changes_of(c)?),
            };
            Some(p)
        };
        if v == Json::Null { Some(None) } else { read().map(Some) }
    }

    /// Java `mergeSync`: the other PC's profile, if it was updated later. True if it was taken.
    pub fn merge_sync(&mut self, remote: &lg_world::json::Json) -> Result<bool, crate::java::Thrown> {
        let Some(theirs) = Profile::parse(&remote.write()).ok_or(crate::java::Thrown)? else { return Ok(false) };
        // the caravan's look goes by when it was picked, the rest by when the profile was updated: the newer of each
        let ours_look = self.look_at > theirs.look_at;
        let their_look = theirs.look_at > self.look_at;
        if theirs.updated_at <= self.updated_at {
            if !their_look {
                return Ok(false);
            }
            // ours is newer, but their look was picked later: it is taken into ours (uploaded as newer than theirs)
            self.take_look(&theirs);
            self.updated_at = self.updated_at.max(theirs.updated_at) + 1;
            self.dirty = true;
            return Ok(true);
        }
        // the season running stays known here (it is not synced)
        let season = std::mem::take(&mut self.season);
        let mine = ours_look.then(|| self.clone());
        *self = Profile { dirty: true, ..theirs };
        if let Some(mine) = mine {
            // a look picked here after theirs stays: the combination uploaded as newer than theirs
            self.take_look(&mine);
            self.updated_at += 1;
        }
        let now = self.updated_at;
        self.set_season(&season, now);
        Ok(true)
    }

    /// Your balloon's colour picked: synced to the server with the profile.
    /// Every pick (the same colour again too) rolls the sides a new colour: never the middle one, nor the sides'
    /// last.
    pub fn set_balloon(&mut self, colour: i32, now: i64) {
        const N: i64 = 9;
        let colour = i64::from(colour).rem_euclid(N);
        let last_side = self.balloon.filter(|b| *b >= N as i32).map(|b| i64::from(b) / N - 1);
        let mut rnd = crate::java::JavaRandom::new(now);
        let side = loop {
            let s = (colour + 1 + i64::from(rnd.next_int(N as i32 - 1))) % N;
            if Some(s) != last_side {
                break s;
            }
        };
        self.balloon = Some((colour + N * (side + 1)) as i32);
        self.keep_look();
        self.look_at = now;
        self.updated_at = now;
        self.dirty = true;
    }

    /// The caravan's look (every season's) as the other profile has it.
    fn take_look(&mut self, other: &Profile) {
        self.balloon = other.balloon;
        self.tether = other.tether;
        self.paint = other.paint;
        self.wheels = other.wheels;
        self.looks = other.looks.clone();
        self.look_at = other.look_at;
    }

    /// The look as it is now.
    fn look(&self) -> Look {
        Look { balloon: self.balloon, tether: self.tether, paint: self.paint, wheels: self.wheels }
    }

    /// Your wagon's wheels picked: synced with the profile (this season's).
    pub fn set_wheels(&mut self, wheels: i32, now: i64) {
        if self.wheels == Some(wheels) {
            return;
        }
        self.wheels = Some(wheels);
        self.keep_look();
        self.look_at = now;
        self.updated_at = now;
        self.dirty = true;
    }

    /// The current look kept as this season's (the earlier seasons' stay as they were).
    fn keep_look(&mut self) {
        if !self.season.is_empty() {
            self.looks.insert(self.season.clone(), self.look());
        }
    }

    /// The season running now (its id; "" not known). Its look is the current one; a season not seen before starts
    /// with the latest earlier season's look (or the look as it is), a copy of its own.
    ///
    /// Never counts as an update of the profile (its `updated_at` stays): a profile not known yet here (a new PC, the
    /// sync not done) must not look newer than the one on the server and replace it, name and guild and all. Until
    /// the profile is known (its name), nothing happens at all.
    pub fn set_season(&mut self, season: &str, _now: i64) {
        if season == self.season || self.ign.trim().is_empty() {
            return;
        }
        self.season = season.to_string();
        if season.is_empty() {
            return;
        }
        let order = |k: &str| k.parse::<i64>().unwrap_or(0);
        let look = match self.looks.get(season) {
            Some(l) => l.clone(),
            None => {
                let inherited = self
                    .looks
                    .iter()
                    .filter(|(k, _)| order(k) < order(season))
                    .max_by_key(|(k, _)| order(k))
                    .map(|(_, l)| l.clone())
                    .unwrap_or_else(|| self.look());
                self.looks.insert(season.to_string(), inherited.clone());
                self.dirty = true;
                inherited
            }
        };
        if look != self.look() {
            self.balloon = look.balloon;
            self.tether = look.tether;
            self.paint = look.paint;
            self.wheels = look.wheels;
            self.dirty = true;
        }
    }

    /// Your wagon's paint picked: synced with the profile (this season's).
    pub fn set_paint(&mut self, paint: i32, now: i64) {
        if self.paint == Some(paint) {
            return;
        }
        self.paint = Some(paint);
        self.keep_look();
        self.look_at = now;
        self.updated_at = now;
        self.dirty = true;
    }

    /// How your balloon is tied to your wagon, picked: synced with the profile.
    pub fn set_tether(&mut self, style: i32, now: i64) {
        if self.tether == Some(style) {
            return;
        }
        self.tether = Some(style);
        self.keep_look();
        self.look_at = now;
        self.updated_at = now;
        self.dirty = true;
    }

    /// Java `update`: what the game shows of you; unknown parts stay as they were.
    pub fn update(&mut self, ign: Option<&str>, guild: Option<&str>, rank: Option<i32>, now: i64) {
        let ign = match ign {
            Some(i) if !i.chars().all(char::is_whitespace) => i.to_string(),
            _ => self.ign.clone(),
        };
        let guild = guild.map_or(self.guild.clone(), |g| g.trim().to_string());
        let rank = rank.unwrap_or(self.guild_rank);
        if ign == self.ign && guild == self.guild && rank == self.guild_rank {
            return;
        }
        self.ign = ign;
        self.guild = guild;
        self.guild_rank = rank;
        self.updated_at = now;
        self.dirty = true;
    }

    /// Java `trackExalts` at startup: copies what the exalts record holds (a different list counts as an update).
    /// The ST sets are counted once the collection is there (`count_st_sets`).
    pub fn start(&mut self, exalt_changes: &[crate::exalt_store::Change], now: i64) {
        self.track_exalts(exalt_changes, now);
    }

    /// Java `trackExalts`' copy, whenever the exalts record changed: a different list counts as an update.
    pub fn track_exalts(&mut self, changes: &[crate::exalt_store::Change], now: i64) {
        if self.exalt_changes.as_deref() == Some(changes) {
            return;
        }
        self.exalt_changes = Some(changes.to_vec());
        self.updated_at = now;
        self.dirty = true;
    }

    /// Java `trackStSets`'s count: when each ST set was completed (all four pieces in the collection; the latest
    /// first find of them), sorted. A change counts as an update.
    pub fn count_st_sets(
        &mut self,
        sets: &[lg_gamedata::st_sets::StSet],
        collection: &crate::collection::Collection,
        zone: &crate::localtime::Zone,
        now: i64,
    ) {
        let mut done = Vec::new();
        for s in sets {
            if s.owned(&|id| collection.contains(id)) != 4 {
                continue;
            }
            let at = s
                .pieces
                .iter()
                .map(|id| collection.entry(*id).and_then(|e| e.first.as_deref()).and_then(|f| zone.parse_local(f)).unwrap_or(0))
                .max()
                .unwrap_or(0);
            done.push(at);
        }
        done.sort_unstable();
        if self.st_sets_done.as_ref() == Some(&done) {
            return;
        }
        self.st_sets_done = Some(done);
        self.updated_at = now;
        self.dirty = true;
    }

    pub fn dump(&self) -> String {
        let q = |s: &str| lg_protocol::dump::to_string(&s.to_string());
        let sts = self
            .st_sets_done
            .as_ref()
            .map_or("null".into(), |v| format!("[{}]", v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")));
        let ex = self.exalt_changes.as_ref().map_or("null".into(), |n| n.len().to_string());
        format!(
            "profile ign={} guild={} rank={} at={} sts={sts} exalts={ex}\n",
            q(&self.ign),
            q(&self.guild),
            self.guild_rank,
            self.updated_at
        )
    }
}

#[cfg(test)]
mod season_look_tests {
    use super::*;

    /// A profile not known yet (no name: a new PC, the sync not done) is left alone by the season, and a known one
    /// is not made newer by it: it can never replace the server's profile.
    #[test]
    fn the_season_never_makes_the_profile_newer() {
        let mut empty = Profile::default();
        empty.set_season("55", 1000);
        assert_eq!((empty.updated_at, empty.dirty, empty.season.as_str(), empty.looks.len()), (0, false, "", 0));
        let mut known = Profile { ign: "Me".into(), guild: "Gob".into(), updated_at: 5, ..Default::default() };
        known.set_season("55", 1000);
        assert_eq!((known.updated_at, known.looks.len()), (5, 1));
        known.set_season("58", 2000);
        assert_eq!(known.updated_at, 5);
    }

    /// A new season starts with the last one's look; changing it there leaves the last one's as it was.
    #[test]
    fn a_new_season_takes_the_last_look_and_keeps_its_own() {
        let mut p = Profile { ign: "Me".into(), ..Default::default() };
        p.set_season("55", 1);
        p.set_tether(2, 2);
        let in_55 = p.looks["55"].clone();
        assert_eq!(in_55.tether, Some(2));
        // the next season: the same look
        p.set_season("58", 3);
        assert_eq!((p.tether, p.looks["58"].clone()), (Some(2), in_55.clone()));
        // changed there: season 55's stays
        p.set_tether(4, 4);
        p.set_balloon(1, 5);
        assert_eq!(p.looks["55"], in_55);
        assert_eq!((p.looks["58"].tether, p.looks["58"].balloon.is_some()), (Some(4), true));
        // the wagon's paint too: this season's only
        p.set_paint(3, 6);
        p.set_wheels(2, 6);
        assert_eq!((p.looks["58"].paint, p.looks["55"].paint), (Some(3), None));
        assert_eq!((p.looks["58"].wheels, p.looks["55"].wheels), (Some(2), None));
        // back in season 55 (another PC's clock): its own look
        p.set_season("55", 7);
        assert_eq!((p.tether, p.paint), (Some(2), None));
        // saved and read back
        let back = Profile::parse(&crate::files::profile(&p)).flatten().expect("profile");
        assert_eq!(back.looks, p.looks);
    }
}

#[cfg(test)]
mod balloon_tests {
    use super::Profile;

    #[test]
    fn each_pick_rolls_new_sides() {
        let mut p = Profile::default();
        let mut last = None;
        for t in 0..20 {
            p.set_balloon(4, 1000 + t);
            let b = p.balloon.expect("picked");
            let (middle, side) = (b % 9, b / 9 - 1);
            assert_eq!(middle, 4);
            assert!(side != 4 && (0..9).contains(&side));
            assert_ne!(Some(side), last, "the same sides twice");
            last = Some(side);
        }
    }
    #[test]
    fn a_look_picked_on_one_pc_survives_a_newer_profile_from_another() {
        let json = |p: &Profile| lg_world::json::parse(&crate::files::profile(p)).unwrap();
        let mut a = Profile { ign: "Me".into(), updated_at: 50, ..Default::default() };
        let mut b = a.clone();
        a.set_balloon(3, 100);
        let picked = a.balloon;
        // the other PC changes something else later, its look still the old one
        b.update(None, Some("Guild"), Some(20), 200);
        // a takes b's guild but keeps its balloon, and is newer than b now
        assert!(a.merge_sync(&json(&b)).unwrap());
        assert_eq!((a.balloon, a.guild.as_str()), (picked, "Guild"));
        assert!(a.updated_at > b.updated_at);
        // b takes it all
        assert!(b.merge_sync(&json(&a)).unwrap());
        assert_eq!((b.balloon, b.guild.as_str()), (picked, "Guild"));
        // and the other way round: b is older but its look newer
        let mut c = Profile { ign: "Me".into(), updated_at: 500, ..Default::default() };
        let mut d = c.clone();
        d.set_tether(2, 300);
        d.updated_at = 300;
        c.look_at = 0;
        assert!(c.merge_sync(&json(&d)).unwrap());
        assert_eq!(c.tether, Some(2));
        assert!(c.updated_at > 500);
        // nothing newer anywhere: nothing taken
        let e = c.clone();
        assert!(!c.merge_sync(&json(&e)).unwrap());
    }
}
