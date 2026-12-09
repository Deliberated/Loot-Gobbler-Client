//! What the app asks the game's web API with your login token (Java: `TomatoData.updateToken`,
//! `charListHttpRequest`, `characterListUpdate`, `CharacterStore.saveRawList`, `updateExalts`, `Friends.fetch`,
//! `Missions.tokenReady`).
//!
//! Java asks on threads of their own; here each fetch runs to its end where Java starts it (the comparison with
//! Java runs Java's that way too).

use crate::realm_character::{self, Exalts};
use crate::{App, holdings};
use lg_world::Abort;

const FRIENDS_EVERY_MS: i64 = 10 * 60_000;
const MISSIONS_EVERY_MS: i64 = 5 * 60_000;

impl App {
    /// HELLO: the game sent your login token (Java `updateToken`). Aborts where Java throws (a refused exaltation
    /// answer).
    pub(crate) fn hello(&mut self, token: &str, now: i64) -> Result<(), Abort> {
        self.token = Some(token.to_string());
        if self.characters.token_ready(token, now) {
            self.fetch_char_list(now);
        }
        self.fetch_friends(token, now);
        self.missions.token = Some(token.to_string());
        if now - self.missions.asked >= MISSIONS_EVERY_MS {
            self.fetch_missions(now);
        }
        self.update_exalts(token, now)
    }

    /// The Characters tab's REFRESH (Java `CharacterStore.fetchAll` with its status line): the whole list now, unless
    /// no login was seen yet, a fetch runs, or the last was less than 10 s ago. The line to show.
    pub fn refresh_characters(&mut self, sniffing: bool, now: i64) -> String {
        let l = &self.characters.login;
        if !l.fetcher {
            // the login token is only seen when the client connects to a map
            return if sniffing {
                "Open your character screen in-game (or change map), then press Refresh again".into()
            } else {
                "Start the sniffer first".into()
            };
        }
        if l.fetching {
            return "Already fetching...".into();
        }
        let wait = l.last_fetch + crate::char_list::MIN_FETCH_MS - now;
        if wait > 0 {
            return format!("Try again in {}s", wait / 1000 + 1);
        }
        if !self.characters.fetch_all(now) {
            return "Already fetching...".into();
        }
        let token = self.characters.login.fetched_token.clone();
        if self.web.background()
            && let Some(t) = self.token.clone()
        {
            self.web_jobs.push((t, crate::web::Job::CharList(crate::web::Then::Refresh(token))));
            return "Fetching...".into();
        }
        let n = self.char_list_request(now);
        self.characters.fetched(n, token);
        refresh_line(n)
    }

    /// `CharacterStore.fetchAll`'s thread: the list, and the token it was asked with if it came.
    pub(crate) fn fetch_char_list(&mut self, now: i64) {
        let token = self.characters.login.fetched_token.clone();
        if self.web.background()
            && let Some(t) = self.token.clone()
        {
            self.web_jobs.push((t, crate::web::Job::CharList(crate::web::Then::Fetched(token))));
            return;
        }
        let n = self.char_list_request(now);
        self.characters.fetched(n, token);
    }

    /// An answer to a request run off the window's thread (see [`crate::web::Web::background`]): taken in as it would
    /// have been where it was asked. The Characters tab's line, for its Refresh.
    pub fn web_answered(&mut self, job: &crate::web::Job, answers: Vec<Option<String>>, now: i64) -> Option<String> {
        use crate::web::{Job, Then};
        let mut a = answers.into_iter();
        match job {
            Job::Missions => {
                let (seasons, player) = (a.next().flatten(), a.next().flatten());
                self.missions.answered(seasons, player, now);
                self.missions.fetching = false;
                None
            }
            Job::Friends => {
                if let Some(xml) = a.next().flatten() {
                    self.friends_answer(&xml);
                }
                None
            }
            Job::CharList(then) => {
                let n = self.char_list_answer(a.next().flatten(), now);
                match then {
                    Then::Fetched(t) => self.characters.fetched(n, t.clone()),
                    Then::Refresh(t) => {
                        self.characters.fetched(n, t.clone());
                        return Some(refresh_line(n));
                    }
                    Then::Nothing => {}
                }
                None
            }
            Job::Exalts => {
                if self.exalts_answered(a.next().flatten(), now).is_err() {
                    crate::applog::err("the exaltations' answer could not be read");
                }
                None
            }
        }
    }
}

/// The Characters tab's line after its Refresh.
fn refresh_line(n: i32) -> String {
    if n > 0 {
        format!("Got {n} characters")
    } else {
        "Refused - open your character screen in-game, or go to the Daily Quest Room / Pet Yard, then press Refresh again".into()
    }
}

impl App {
    /// Java `charListHttpRequest`: the whole list (with the vault; failing that, without), read into the records.
    /// How many characters came (0: none, refused, or Java threw while reading it).
    pub(crate) fn char_list_request(&mut self, now: i64) -> i32 {
        let Some(token) = self.token.clone() else { return 0 };
        let full = self.web.request(&token, "char/list", "&muleDump=true");
        let answer = match full {
            Some(f) if !f.contains("<Error") => Some(f),
            _ => self.web.request(&token, "char/list", ""),
        };
        self.char_list_answer(answer, now)
    }

    /// The character list's answer read into the records: how many characters came.
    fn char_list_answer(&mut self, answer: Option<String>, now: i64) -> i32 {
        let Some(answer) = answer else { return 0 };
        let list = match realm_character::char_list(&answer, &mut self.realm_exalts) {
            Ok(Some(l)) if !l.is_empty() => l,
            _ => return 0,
        };
        if self.character_list_update(&list, now).is_err() {
            return 0;
        }
        self.save_raw_list(&answer, now);
        list.len() as i32
    }

    /// Java `characterListUpdate`: into the characters (and the UPE rules' pet check); then Tomato's pet of the
    /// character you play, which throws for one whose pet has no abilities.
    fn character_list_update(&mut self, list: &[realm_character::RealmCharacter], now: i64) -> Result<(), crate::java::Thrown> {
        let pets = self.characters.import_list(self.world.data(), list, now)?;
        let c = crate::upe::Ctx { data: self.world.data(), zone: &self.zone, now };
        self.upe.pets(&c, &pets, now);
        let me = self.world.char_id;
        if me != -1
            && let Some(r) = list.iter().find(|r| r.char_id == me)
            && r.pet_abilities.is_none()
        {
            return Err(crate::java::Thrown); // makePet: currentChar.petAbilitys[0]
        }
        Ok(())
    }

    /// Java `saveRawList`: the enchantments of what each character holds, the characters gone from the list, the
    /// vault, the pets; each on its own (what throws is only logged), then the list is kept for the next start.
    fn save_raw_list(&mut self, xml: &str, now: i64) {
        if crate::java::is_blank(xml) {
            return;
        }
        let time = self.zone.local_date_time(now);
        let ctx = holdings::Ctx { data: self.world.data(), now, time: &time };
        let _ = self.characters.import_item_data(xml, now, Some((&ctx, &mut self.collection, &mut self.holdings)));
        let _ = self.characters.bury_missing(xml, now);
        self.holdings.seed_once(&ctx, &self.characters.living());
        self.holdings.listed_vault(&ctx, holdings::vault_from_char_list(xml));
        // the saddlebags before, to log what went in and out since
        type Bags = Vec<(i32, Option<Vec<i32>>, Option<Vec<i32>>)>;
        let items = |b: &Option<crate::pet_store::Saddlebag>| b.as_ref().map(|b| b.items.clone());
        let before: Bags = self.pets.pets.iter().map(|(id, p)| (*id, items(&p.saddlebag), items(&p.seasonal_saddlebag))).collect();
        let _ = self.pets.import_char_list(xml, now);
        for (id, p) in &self.pets.pets {
            let was = before.iter().find(|b| b.0 == *id);
            for (seasonal, bag, old) in
                [(false, &p.saddlebag, was.and_then(|b| b.1.as_deref())), (true, &p.seasonal_saddlebag, was.and_then(|b| b.2.as_deref()))]
            {
                if let Some(bag) = bag {
                    self.saddlebag_log.compare(now, *id, seasonal, old, &bag.items);
                }
            }
        }
        self.characters.saved_list = Some(xml.to_string()); // char-list.xml, read at the first lookup if not yet
        self.characters.saved_list_dirty = true;
        self.vault_changes();
    }

    /// Java `updateExalts`: once, the account's exaltations; progress beyond what was kept from earlier was earned
    /// since (credited to the dungeon visits), then kept.
    fn update_exalts(&mut self, token: &str, now: i64) -> Result<(), Abort> {
        if self.updated_exalts {
            return Ok(());
        }
        self.updated_exalts = true;
        if self.web.background() {
            self.web_jobs.push((token.to_string(), crate::web::Job::Exalts));
            return Ok(());
        }
        let answer = self.web.request(token, "account/listPowerUpStats", "");
        self.exalts_answered(answer, now)
    }

    /// The exaltations' answer taken in.
    fn exalts_answered(&mut self, answer: Option<String>, now: i64) -> Result<(), Abort> {
        let Some(answer) = answer else {
            return Err(Abort("a refused exaltation answer (Java parses null)"));
        };
        let ok =
            realm_character::exalts_answer(&answer, &mut self.realm_exalts).map_err(|_| Abort("an exaltation answer Java cannot read"))?;
        if !ok {
            return Ok(());
        }
        // LootGUI.updateExaltStats: the loot boxes (and their item and enchant pings) start now
        self.loot_shown = true;
        // new HashMap<>(RealmCharacter.exalts): its order
        let keys: Vec<(i32, i32)> = self.realm_exalts.keys().map(|&k| (k, k)).collect();
        let order = lg_world::fight::java_bucket_order(&keys, lg_world::fight::java_buckets_copied(keys.len()));
        for cls in order {
            let value = self.realm_exalts[&cls].clone();
            if let (Some(kept), Some(v)) = (self.exalts.progress(cls).cloned(), value)
                && kept != v
            {
                self.dungeon_visits.exalt_progress(cls, &kept, &v, now);
            }
        }
        let all: Vec<(i32, Option<Vec<i32>>)> = self.realm_exalts.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.exalts.update_all(&all, now);
        self.profile.track_exalts(&self.exalts.changes, now);
        Ok(())
    }

    /// Java `Friends.fetch`: at most every 10 minutes.
    fn fetch_friends(&mut self, token: &str, now: i64) {
        if now - self.friends_asked < FRIENDS_EVERY_MS {
            return;
        }
        self.friends_asked = now;
        if self.web.background() {
            self.web_jobs.push((token.to_string(), crate::web::Job::Friends));
            return;
        }
        let Some(xml) = self.web.request(token, "friends/getList", "") else { return };
        self.friends_answer(&xml);
    }

    fn friends_answer(&mut self, xml: &str) {
        if crate::java::is_blank(xml) || xml.contains("<Error") {
            return;
        }
        self.friends.answered(xml);
    }

    /// The Quests page's Refresh (Java `Missions.fetch` from its button): asked again now, if the game's login is known.
    pub fn refresh_missions(&mut self, now: i64) {
        self.fetch_missions(now);
    }

    /// Java `Missions.fetch`: the missions and your progress.
    pub(crate) fn fetch_missions(&mut self, now: i64) {
        let Some(t) = self.missions.token.clone() else { return };
        if self.missions.fetching {
            return;
        }
        self.missions.fetching = true;
        self.missions.asked = now;
        if self.web.background() {
            self.web_jobs.push((t, crate::web::Job::Missions));
            return;
        }
        let seasons = self.web.request(&t, "missions/getClientSeasons", "");
        let player = self.web.request(&t, "missions/getPlayerMissions", "");
        self.missions.answered(seasons, player, now);
        self.missions.fetching = false;
    }

    /// The login part of the dump, as `oracle/WorldOracle.java` writes Java's (tokens as checksums).
    pub(crate) fn login_dump(&self) -> String {
        let crc = |t: &Option<String>| t.as_ref().map_or("null".into(), |t| format!("#{:08x}", lg_protocol::dump::crc32(t.as_bytes())));
        let l = &self.characters.login;
        let ex: Vec<String> = self
            .realm_exalts
            .iter()
            .map(|(k, v)| {
                format!(
                    "{k}={}",
                    v.as_ref().map_or("null".into(), |v| format!("[{}]", v.iter().map(i32::to_string).collect::<Vec<_>>().join(",")))
                )
            })
            .collect();
        let friends: Vec<&str> = self.friends.names.iter().map(String::as_str).collect();
        format!(
            "login token={} fetcher={} fetched={} list={} last={} fetching={} exaltsAsked={} savedList={}/{}\nrealm exalts [{}]\nfriends [{}] asked={}\nmissions asked={} fetching={} seasons={} player={}\nweb [{}]\n",
            crc(&self.token),
            l.fetcher,
            crc(&l.fetched_token),
            crc(&l.list_token),
            l.last_fetch,
            l.fetching,
            self.updated_exalts,
            self.characters.saved_list.as_ref().map_or("null".into(), |s| format!("{:08x}", lg_protocol::dump::crc32(s.as_bytes()))),
            self.characters.saved_list_read,
            ex.join(","),
            friends.join(","),
            self.friends_asked,
            self.missions.asked,
            self.missions.fetching,
            self.missions.seasons_file.as_ref().map_or("null".into(), |s| format!("{:08x}", lg_protocol::dump::crc32(s.as_bytes()))),
            self.missions.player_file.as_ref().map_or("null".into(), |s| format!("{:08x}", lg_protocol::dump::crc32(s.as_bytes()))),
            self.web.requests().join(",")
        )
    }
}

/// Tomato's exaltations, for the type's users.
pub type RealmExalts = Exalts;

#[cfg(test)]
mod refresh_tests {
    /// The live web: nothing asked on the window's thread.
    struct Background;
    impl crate::web::Web for Background {
        fn request(&mut self, _: &str, kind: &str, _: &str) -> Option<String> {
            panic!("{kind} asked on the window's thread")
        }
        fn requests(&self) -> &[String] {
            &[]
        }
        fn background(&self) -> bool {
            true
        }
    }

    #[test]
    fn the_live_web_is_asked_off_the_window_thread() {
        use crate::web::{Job, Then};
        let mut a = crate::App::new(lg_world::World::new(lg_gamedata::GameData::default()), 0);
        a.web = Box::new(Background);
        a.hello("t", 1_000_000_000).unwrap();
        let jobs: Vec<Job> = a.web_jobs.iter().map(|(_, j)| j.clone()).collect();
        assert!(jobs.contains(&Job::Missions) && jobs.contains(&Job::Friends) && jobs.contains(&Job::Exalts));
        assert!(jobs.iter().any(|j| matches!(j, Job::CharList(Then::Fetched(_)))));
        assert!(a.missions.fetching);
        // the answers come later: taken in then
        a.web_answered(&Job::Missions, vec![None, None], 1);
        assert!(!a.missions.fetching);
        a.web_answered(&Job::CharList(Then::Fetched(None)), vec![None], 2);
        assert!(!a.characters.login.fetching);
        a.characters.login.last_fetch = -100_000;
        assert_eq!(a.refresh_characters(true, 20_000), "Fetching...");
        assert!(a.web_answered(&Job::CharList(Then::Refresh(None)), vec![None], 2).unwrap().starts_with("Refused"));
    }

    #[test]
    fn refresh_says_what_java_says() {
        let mut a = crate::App::new(lg_world::World::new(lg_gamedata::GameData::default()), 0);
        assert_eq!(a.refresh_characters(false, 0), "Start the sniffer first");
        assert!(a.refresh_characters(true, 0).starts_with("Open your character screen"));
        a.token = Some("t".into());
        a.characters.login.fetcher = true;
        a.characters.login.last_fetch = -100_000;
        assert!(a.refresh_characters(true, 0).starts_with("Refused")); // the offline web refuses
        assert_eq!(a.refresh_characters(true, 3_000), "Try again in 8s");
    }
}
