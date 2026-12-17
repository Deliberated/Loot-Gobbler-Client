//! Cheater reports: players the members of your Gobbler server reported as cheaters. Shared through the server, so
//! every member's Gobbler marks a reported player wherever they show up (the DPS tab's damage tables and run list).

use crate::server::{boolean, long, text};
use lg_world::json::Json;
use std::collections::HashMap;

/// One member's report: why, where, when; who only for moderators (empty otherwise).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Note {
    pub reason: String,
    pub dungeon: String,
    pub at: i64,
    pub by: String,
}

/// A reported player: how many members reported them, the latest when, whether you did, and the reports.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reported {
    pub ign: String,
    pub count: u32,
    pub last: i64,
    pub mine: bool,
    pub notes: Vec<Note>,
}

/// A player members' Gobblers saw as a potential cheater (the god mode rule held for them in a boss fight): in how
/// many runs, by how many members, the latest run's start, and whether yours is among them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flagged {
    pub ign: String,
    pub runs: u32,
    pub users: u32,
    pub last: i64,
    pub mine: bool,
}

impl Flagged {
    /// How many other members' Gobblers flagged them.
    pub fn others(&self) -> u32 {
        self.users.saturating_sub(u32::from(self.mine))
    }
}

/// The flagged players by lower-case name.
pub fn flagged_of(j: &Json) -> HashMap<String, Flagged> {
    let Some(Json::Array(a)) = j.get("flagged") else { return HashMap::new() };
    a.iter()
        .map(|r| {
            let f = Flagged {
                ign: text(r.get("ign")),
                runs: long(r.get("runs")).max(0) as u32,
                users: long(r.get("users")).max(0) as u32,
                last: long(r.get("last")),
                mine: boolean(r.get("mine")),
            };
            (f.ign.to_lowercase(), f)
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// The potential cheaters in these runs (the god mode rule held for them in a boss fight; not you), as the server
/// takes them: name, run start, dungeon; oldest run first, only runs that started after `after`, whole runs up to
/// `most` sightings. Also the start of the last run taken (`after` when none).
pub fn sightings(runs: &[crate::dps_history::Run], after: i64, most: usize) -> (Vec<(String, i64, String)>, i64) {
    let mut list: Vec<&crate::dps_history::Run> = runs.iter().filter(|r| !r.hidden && !r.guild_hall && r.start > after).collect();
    list.sort_by_key(|r| r.start);
    let mut out = Vec::new();
    let mut upto = after;
    for r in list {
        let mut seen: Vec<String> = Vec::new();
        for b in &r.bosses {
            for p in b.players.iter().filter(|p| crate::suspects::god_mode(b, p) && reportable(&p.name)) {
                if !seen.iter().any(|s| s.eq_ignore_ascii_case(&p.name)) {
                    seen.push(p.name.clone());
                }
            }
        }
        if !out.is_empty() && out.len() + seen.len() > most {
            break;
        }
        out.extend(seen.into_iter().map(|n| (n, r.start, r.dungeon.clone())));
        upto = r.start;
    }
    (out, upto)
}

/// The reported players by lower-case name.
pub fn reports_of(j: &Json) -> HashMap<String, Reported> {
    let Some(Json::Array(a)) = j.get("reports") else { return HashMap::new() };
    a.iter()
        .map(|r| {
            let notes = match r.get("notes") {
                Some(Json::Array(n)) => n
                    .iter()
                    .map(|n| Note {
                        reason: text(n.get("reason")),
                        dungeon: text(n.get("dungeon")),
                        at: long(n.get("at")),
                        by: text(n.get("by")),
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let p = Reported {
                ign: text(r.get("ign")),
                count: long(r.get("count")).max(0) as u32,
                last: long(r.get("last")),
                mine: boolean(r.get("mine")),
                notes,
            };
            (p.ign.to_lowercase(), p)
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// A name the server takes: letters only.
pub fn reportable(ign: &str) -> bool {
    !ign.is_empty() && ign.len() <= 20 && ign.chars().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_list_by_lower_case_name() {
        let j = lg_world::json::parse(
            r#"{"reports":[{"ign":"Sneaky","count":2,"last":5,"mine":true,"notes":[{"reason":"no damage","dungeon":"Nest","at":5,"by":"Amy"}]},{"ign":"","count":1}]}"#,
        )
        .unwrap();
        let r = reports_of(&j);
        assert_eq!(r.len(), 1);
        let s = &r["sneaky"];
        assert_eq!((s.count, s.mine, s.notes[0].dungeon.as_str(), s.notes[0].by.as_str()), (2, true, "Nest", "Amy"));
        assert!(reportable("Sneaky") && !reportable("Two Words") && !reportable(""));
    }

    #[test]
    fn sightings_per_run_oldest_first_and_flagged_read_back() {
        use crate::dps_history::{Boss, PlayerRow, Run};
        let pl = |name: &str, damage: i32, taken: i32, me: bool| PlayerRow { name: name.into(), damage, taken, me, ..Default::default() };
        let run = |start: i64| Run {
            dungeon: "Nest".into(),
            start,
            bosses: vec![Boss {
                fight_ms: 60_000,
                players: vec![pl("Sneaky", 500, 0, false), pl("Me", 500, 0, true), pl("Honest", 500, 900, false)],
                ..Default::default()
            }],
            ..Default::default()
        };
        let runs = vec![run(30), run(10), run(20)];
        let (list, upto) = sightings(&runs, 10, 500);
        assert_eq!(list, vec![("Sneaky".to_string(), 20, "Nest".to_string()), ("Sneaky".to_string(), 30, "Nest".to_string())]);
        assert_eq!(upto, 30);
        assert_eq!(sightings(&runs, 0, 1).1, 10);
        let j = lg_world::json::parse(r#"{"flagged":[{"ign":"Sneaky","runs":3,"users":2,"last":9,"mine":true}]}"#).unwrap();
        assert_eq!(flagged_of(&j)["sneaky"].others(), 1);
    }
}
