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
}
