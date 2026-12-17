//! Each pet's saddlebag over time (`saddlebag-log.json`): what was put in, what was taken out, and when. The
//! saddlebag is seen in the character list (at each login), so a change is dated to the time it was first seen.

use lg_world::json::{self, Json};
use std::collections::BTreeMap;

/// The most entries kept (the oldest go first).
const MAX: usize = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// When it was seen (ms).
    pub at: i64,
    /// The pet's instance id.
    pub pet: i32,
    /// Its seasonal saddlebag (else the regular one).
    pub seasonal: bool,
    pub item: i32,
    /// Put in (else taken out).
    pub put: bool,
}

#[derive(Debug, Default)]
pub struct SaddlebagLog {
    /// Written at the next save.
    pub dirty: bool,
    /// Oldest first.
    pub entries: Vec<Entry>,
}

impl SaddlebagLog {
    /// What was kept, if anything.
    pub fn load(dir: &std::path::Path) -> SaddlebagLog {
        let text = std::fs::read_to_string(dir.join("saddlebag-log.json")).unwrap_or_default();
        SaddlebagLog { dirty: false, entries: Self::parse(&text) }
    }

    /// The entries in the file's text.
    fn parse(text: &str) -> Vec<Entry> {
        let mut log = SaddlebagLog::default();
        let Ok(Json::Array(a)) = json::parse(text) else { return log.entries };
        let num = |v: Option<&Json>| v.and_then(|j| j.as_string().ok()).and_then(|s| s.parse::<i64>().ok());
        for e in &a {
            let (Some(at), Some(pet), Some(item)) = (num(e.get("at")), num(e.get("pet")), num(e.get("item"))) else { continue };
            let flag = |k: &str| e.get(k).and_then(|j| j.as_string().ok()).is_some_and(|s| s == "true");
            log.entries.push(Entry { at, pet: pet as i32, seasonal: flag("seasonal"), item: item as i32, put: flag("put") });
        }
        log.entries
    }

    /// Another PC's log: what it saw that this one did not is added (one copy for each it has more of).
    pub fn merge_sync(&mut self, remote: &Json) -> bool {
        let theirs = Self::parse(&remote.write());
        let mut changed = false;
        let mut counted: Vec<(Entry, usize)> = Vec::new();
        for t in theirs {
            match counted.iter_mut().find(|(x, _)| *x == t) {
                Some((_, n)) => *n += 1,
                None => counted.push((t, 1)),
            }
        }
        for (t, n) in counted {
            let have = self.entries.iter().filter(|x| **x == t).count();
            for _ in have..n {
                self.entries.push(t.clone());
                changed = true;
            }
        }
        if changed {
            self.entries.sort_by_key(|e| e.at);
            if self.entries.len() > MAX {
                let extra = self.entries.len() - MAX;
                self.entries.drain(..extra);
            }
            self.dirty = true;
        }
        changed
    }

    /// The file's text.
    pub fn json(&self) -> String {
        let parts: Vec<String> = self
            .entries
            .iter()
            .map(|e| format!("{{\"at\":{},\"pet\":{},\"seasonal\":{},\"item\":{},\"put\":{}}}", e.at, e.pet, e.seasonal, e.item, e.put))
            .collect();
        format!("[{}]", parts.join(",\n"))
    }

    /// A saddlebag seen anew: what it holds more of was put in, what it holds less of taken out (one entry a copy).
    /// Nothing for one not seen before.
    pub fn compare(&mut self, at: i64, pet: i32, seasonal: bool, before: Option<&[i32]>, after: &[i32]) {
        let Some(before) = before else { return };
        let count = |items: &[i32]| {
            let mut m: BTreeMap<i32, i64> = BTreeMap::new();
            for i in items.iter().filter(|i| **i > 0) {
                *m.entry(*i).or_default() += 1;
            }
            m
        };
        let (old, new) = (count(before), count(after));
        let items: std::collections::BTreeSet<i32> = old.keys().chain(new.keys()).copied().collect();
        for item in items {
            let d = new.get(&item).copied().unwrap_or(0) - old.get(&item).copied().unwrap_or(0);
            for _ in 0..d.abs() {
                self.entries.push(Entry { at, pet, seasonal, item, put: d > 0 });
                self.dirty = true;
            }
        }
        if self.entries.len() > MAX {
            let extra = self.entries.len() - MAX;
            self.entries.drain(..extra);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_changed_in_a_saddlebag() {
        let mut log = SaddlebagLog::default();
        // first seen: nothing to compare with
        log.compare(1, 41, false, None, &[583, 583]);
        assert!(log.entries.is_empty());
        // one vial used, a key put in
        log.compare(2, 41, false, Some(&[-1, 583, 10024, 583]), &[-1, 583, 10024, 1234]);
        assert_eq!(
            log.entries,
            vec![
                Entry { at: 2, pet: 41, seasonal: false, item: 583, put: false },
                Entry { at: 2, pet: 41, seasonal: false, item: 1234, put: true }
            ]
        );
        // kept as written
        let dir = std::env::temp_dir().join(format!("lg-saddlebag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("saddlebag-log.json"), log.json()).unwrap();
        assert_eq!(SaddlebagLog::load(&dir).entries, log.entries);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
