//! A character's statistics as the character list sends them (`PCStats`, Java: `RealmCharacterStats.decode`): of
//! them the app keeps how often each dungeon was completed.
//!
//! The string is the game's base64 variant of: a little-endian flag, then (if not 0) a bit mask saying which statistics
//! follow, then those as compressed ints, in Java's fixed order ([`crate::pc_stats_table::PARSE_ORDER`]). The mask was
//! 16 bytes (statistics 0-127); the game now starts with the magic flag `0xBAADF00E` and sends 32 (0-255). Read as 16,
//! the 16 extra (zero) bytes became the first 16 values and every count after them slid 16 places.

use crate::pc_stats_table::{DUNGEON_COUNTS, PARSE_ORDER};

/// Java `decode`, for the dungeon counts (in Java's `dungeonStats` order): None where Java throws before it fills them
/// (a malformed string, too short for the flag). A read that runs out after the flag keeps what was read.
pub fn dungeon_counts(pc_stats: &str) -> Option<Vec<i32>> {
    let data = lg_gamedata::enchants::six_bit_bytes(pc_stats).ok()?;
    let flag = u32::from_le_bytes(data.get(..4)?.try_into().expect("4 bytes"));
    let mut counts = vec![0i32; DUNGEON_COUNTS];
    if flag != 0 {
        let mask = if flag == MAGIC { 32 } else { 16 };
        let _ = read(&data[4..], &mut counts, mask); // Java catches what goes wrong here
    }
    Some(counts)
}

/// The flag the game starts the statistics with now: a 32-byte mask follows.
const MAGIC: u32 = 0xBAAD_F00E;

/// The counts by dungeon name. Each name is found by the statistic's number: the counts' order and the order of
/// the names do not match (the Spider Den's count once showed as the Spectral Penitentiary's, and the other way).
pub fn named(counts: &[i32]) -> Vec<(&'static str, i32)> {
    PARSE_ORDER
        .iter()
        .filter(|(_, at)| *at >= 0)
        .filter_map(|&(id, at)| {
            let name = lg_gamedata::char_stats::CHARACTER_STATISTICS.iter().find(|s| s.0 == id)?.2;
            Some((name, counts.get(at as usize).copied().unwrap_or(0)))
        })
        .collect()
}

fn read(data: &[u8], counts: &mut [i32], mask: usize) -> Option<()> {
    let mut at = 0;
    let mut byte = || -> Option<u8> {
        let b = *data.get(at)?;
        at += 1;
        Some(b)
    };
    let mut bits = [false; 256];
    for i in 0..mask {
        let b = byte()?;
        for k in 0..8 {
            bits[i * 8 + k] = b & (1 << k) != 0;
        }
    }
    for &(id, dungeon) in PARSE_ORDER {
        if id == -1 {
            continue;
        }
        if !*bits.get(usize::try_from(id).ok()?)? {
            continue; // an id past the bits throws in Java: the rest is not read
        }
        // BufferReader.readCompressedInt, Java's int arithmetic
        let mut u = byte()?;
        let negative = u & 64 != 0;
        let mut shift = 6u32;
        let mut value = i32::from(u & 63);
        while u & 128 != 0 {
            u = byte()?;
            value |= i32::from(u & 127).wrapping_shl(shift);
            shift += 7;
        }
        if negative {
            value = value.wrapping_neg();
        }
        if dungeon >= 0 {
            counts[dungeon as usize] = value;
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes() {
        assert_eq!(dungeon_counts("AAAAAA=="), Some(vec![0; DUNGEON_COUNTS]), "flag 0: nothing follows");
        assert_eq!(dungeon_counts("AA"), None, "too short");
        assert_eq!(dungeon_counts("AAA"), None, "malformed");
        // flag 1, the bits cut short: what was read stays (nothing)
        assert_eq!(dungeon_counts("AQAAAAE="), Some(vec![0; DUNGEON_COUNTS]));
    }

    #[test]
    fn reads_the_32_byte_mask() {
        // a priest's statistics (2026-12-02): 55,000 shots fired, then 2 Tombs, 5 Ocean Trenches, 1 Manor, 1 Nest
        let s = "DvCtuhFwH_8YCSAEB_zwYAO9SNAAAAAAAAAAAAAAAAAAAAAAmNsGkmu6DJ6QGzmbAaYLlAOXAgUmBCyEAgIFAQEBAQEBAQ0CAgI1LASyAboBvAEmECErGgOXAQUDCAIFowENB4EBCgME";
        let c = dungeon_counts(s).unwrap();
        // the counts' indices (pc_stats_table): Tomb 66, Ocean Trench 40, Manor 36, The Nest 61
        assert_eq!((c[66], c[40], c[36], c[61]), (2, 5, 1, 1));
    }

    #[test]
    fn names_each_count_by_its_statistic() {
        // a priest (2026-12-02) with one Spider Den and no Spectral Penitentiary
        let s = "DvCtuhFwH_8YCSAEB_zwYAO9SNAAAAAAAAAAAAAAAAAAAAAAmNsGkmu6DJ6QGzmbAaYLlAOXAgUmBCyEAgIFAQEBAQEBAQ0CAgI1LASyAboBvAEmECErGgOXAQUDCAIFowENB4EBCgME";
        let all = named(&dungeon_counts(s).unwrap());
        let of = |d: &str| all.iter().find(|(n, _)| *n == d).map_or(0, |x| x.1);
        assert_eq!((of("Tomb of the Ancients"), of("Ocean Trench"), of("The Nest")), (2, 5, 1));
        // every count has its own name, and every one of them a dungeon's
        let mut names: Vec<&str> = all.iter().map(|x| x.0).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        assert!(names.iter().all(|n| lg_gamedata::char_stats::dungeon_names().any(|d| d == *n)));
        // the two that were swapped: Spider Den (statistic 9) and Spectral Penitentiary (125)
        let spider = crate::pc_stats_table::PARSE_ORDER.iter().find(|s| s.0 == 9).unwrap().1 as usize;
        let mut counts = vec![0; crate::pc_stats_table::DUNGEON_COUNTS];
        counts[spider] = 1;
        let n = named(&counts);
        assert_eq!(n.iter().filter(|x| x.1 > 0).map(|x| x.0).collect::<Vec<_>>(), vec!["Spider Den"]);
    }
}
