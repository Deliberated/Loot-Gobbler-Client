//! The records that were kept on one PC only, synced with the server too: each PC's dungeon counts (`dungeon.stats`,
//! by the PC's id, shown summed), and the logs (levelling, exaltation changes, saddlebags, forging, drop owners,
//! the dungeons' loot), whose entries every PC adds to without counting one twice.

use crate::App;
use crate::gson_out::{self, array};
use lg_world::json::{self, Json};
use lg_world::loot::{DungeonInfo, DungeonStats};
use std::collections::BTreeMap;
use std::path::Path;

/// This PC's id among the player's PCs.
const DEVICE_FILE: &str = "device-id.txt";
/// The other PCs' dungeon counts, as the server had them.
pub const OTHERS_FILE: &str = "dungeon_stats_others.json";

/// This PC's id, made once and kept.
pub fn device_id(dir: &Path) -> String {
    if let Ok(id) = std::fs::read_to_string(dir.join(DEVICE_FILE)) {
        let id = id.trim();
        if !id.is_empty() {
            return id.to_string();
        }
    }
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    h.write_u32(std::process::id());
    let id = format!("pc{:016x}", h.finish());
    let _ = std::fs::write(dir.join(DEVICE_FILE), &id);
    id
}

/// The other PCs' dungeon counts kept, if any.
pub fn others_load(dir: &Path) -> BTreeMap<String, BTreeMap<String, DungeonInfo>> {
    std::fs::read_to_string(dir.join(OTHERS_FILE)).ok().and_then(|t| json::parse(&t).ok()).map(|j| others_of(&j, "")).unwrap_or_default()
}

/// The PCs' counts in a document by PC id, but `own`'s.
fn others_of(v: &Json, own: &str) -> BTreeMap<String, BTreeMap<String, DungeonInfo>> {
    let Json::Object(o) = v else { return BTreeMap::new() };
    o.iter().filter(|(k, _)| k != own).filter_map(|(k, d)| Some((k.clone(), DungeonStats::parse(&d.write())?.data))).collect()
}

/// One PC's counts in `dungeon.stats`' shape.
fn stats_json(data: &BTreeMap<String, DungeonInfo>) -> String {
    crate::files::dungeon_stats(&DungeonStats { data: data.clone(), ..Default::default() })
}

/// The other PCs' counts, the file's text.
pub fn others_json(others: &BTreeMap<String, BTreeMap<String, DungeonInfo>>) -> String {
    gson_out::map(others.iter().map(|(k, d)| (k.clone(), Some(stats_json(d)))))
}

/// A document's lines (an array of strings).
fn lines_of(v: &Json) -> Vec<String> {
    match v {
        Json::Array(a) => a.iter().filter_map(|l| l.as_string().ok()).collect(),
        _ => Vec::new(),
    }
}

fn lines_json<'a>(lines: impl IntoIterator<Item = &'a str>) -> String {
    array(lines.into_iter().map(gson_out::string))
}

/// Adds what `theirs` has more of: an entry seen n times there and m < n here is added n - m times.
fn add_missing<T: Clone + PartialEq>(own: &mut Vec<T>, theirs: Vec<T>) -> bool {
    let mut added = false;
    let mut counted: Vec<(T, usize)> = Vec::new();
    for t in theirs {
        match counted.iter_mut().find(|(x, _)| *x == t) {
            Some((_, n)) => *n += 1,
            None => counted.push((t, 1)),
        }
    }
    for (t, n) in counted {
        let have = own.iter().filter(|x| **x == t).count();
        for _ in have..n {
            own.push(t.clone());
            added = true;
        }
    }
    added
}

impl App {
    pub(crate) fn shared_export(&self, kind: &str) -> Option<String> {
        Some(match kind {
            "dungeon_stats" => {
                let mut all = self.world.dungeon_stats.others.clone();
                all.insert(self.device_id.clone(), self.world.dungeon_stats.data.clone());
                others_json(&all)
            }
            "levelling" => {
                let text = self.levelling.lines("\n");
                lines_json(text.lines())
            }
            "exalt_changes" => array(self.exalts.changes.iter().map(crate::files::exalt_change)),
            "saddlebag_log" => self.saddlebag_log.json(),
            "forge_log" => {
                let lines: Vec<String> = self.collection.forges.iter().map(|f| f.line()).collect();
                lines_json(lines.iter().map(String::as_str))
            }
            "drop_owners" => {
                let lines: Vec<String> = self.collection.owners.iter().map(|(i, at, c)| format!("{i},{at},{c}")).collect();
                lines_json(lines.iter().map(String::as_str))
            }
            "dungeon_loot" => crate::discord::dungeon_loot_json(&self.dungeon_loot),
            _ => return None,
        })
    }

    pub(crate) fn shared_merge(&mut self, kind: &str, remote: &Json) -> Option<bool> {
        Some(match kind {
            "dungeon_stats" => {
                let theirs = others_of(remote, &self.device_id);
                let mut changed = false;
                for (k, d) in theirs {
                    if self.world.dungeon_stats.others.get(&k) != Some(&d) {
                        self.world.dungeon_stats.others.insert(k, d);
                        changed = true;
                    }
                }
                self.dungeon_stats_others_dirty |= changed;
                changed
            }
            "levelling" => self.levelling.merge_lines(&lines_of(remote)),
            "exalt_changes" => {
                let theirs = crate::exalt_store::changes_of(remote).unwrap_or_default();
                let changed = add_missing(&mut self.exalts.changes, theirs);
                if changed {
                    self.exalts.changes.sort_by_key(|c| c.t);
                    self.exalts.dirty = true;
                }
                changed
            }
            "saddlebag_log" => self.saddlebag_log.merge_sync(remote),
            "forge_log" => {
                let theirs: Vec<_> = lines_of(remote).iter().filter_map(|l| crate::collection::Forging::parse(l)).collect();
                let changed = add_missing(&mut self.collection.forges, theirs);
                if changed {
                    self.collection.forges.sort_by_key(|f| f.at);
                    self.collection.forges_dirty = true;
                }
                changed
            }
            "drop_owners" => {
                let theirs: Vec<(i32, i64, i32)> = lines_of(remote)
                    .iter()
                    .filter_map(|l| {
                        let v: Vec<&str> = l.split(',').map(str::trim).collect();
                        Some((v.first()?.parse().ok()?, v.get(1)?.parse().ok()?, v.get(2)?.parse().ok()?))
                    })
                    .collect();
                let changed = add_missing(&mut self.collection.owners, theirs);
                if changed {
                    self.collection.owners.sort_by_key(|o| o.1);
                    self.collection.owners_dirty = true;
                }
                changed
            }
            "dungeon_loot" => {
                let theirs = crate::discord::dungeon_loot_parse(&remote.write());
                let mut changed = false;
                for t in theirs {
                    match self.dungeon_loot.iter_mut().find(|d| d.start == t.start) {
                        Some(d) => {
                            if t.items.len() > d.items.len() {
                                let (visits, shared) = (std::mem::take(&mut d.visits), d.shared);
                                *d = t.clone();
                                d.visits = visits;
                                d.shared = shared;
                                changed = true;
                            }
                            if t.shared && !d.shared && t.items.len() >= d.items.len() {
                                d.shared = true;
                                changed = true;
                            }
                            for v in t.visits {
                                if !d.visits.contains(&v) {
                                    d.visits.push(v);
                                    changed = true;
                                }
                            }
                        }
                        None => {
                            self.dungeon_loot.push(t);
                            changed = true;
                        }
                    }
                }
                if changed {
                    self.dungeon_loot.sort_by_key(|d| d.start);
                    self.dungeon_loot_dirty = true;
                }
                changed
            }
            _ => return None,
        })
    }

    pub(crate) fn shared_count(&self, kind: &str) -> Option<usize> {
        Some(match kind {
            "dungeon_stats" => self.world.dungeon_stats.data.values().map(|i| i.entered as usize).sum(),
            "levelling" => self.levelling.marks.len(),
            "exalt_changes" => self.exalts.changes.len(),
            "saddlebag_log" => self.saddlebag_log.entries.len(),
            "forge_log" => self.collection.forges.len(),
            "drop_owners" => self.collection.owners.len(),
            "dungeon_loot" => self.dungeon_loot.len(),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_only_what_is_missing() {
        let mut own = vec![1, 2, 2, 3];
        assert!(add_missing(&mut own, vec![2, 2, 2, 4]));
        own.sort();
        assert_eq!(own, vec![1, 2, 2, 2, 3, 4]);
        assert!(!add_missing(&mut own, vec![1, 2, 3]));
    }
}
