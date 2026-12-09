//! The other items that save you when hit low on life (see `lg_gamedata::save_procs`): the Protective Matrices'
//! Invulnerable, the Heart of the Eternal Pyre's Healing and Berserk, the Amulet of Dispersion's heal. As with the
//! amulet (see [`crate::amulet_saves`]) nothing is guessed: a proc is the game putting the item's conditions on you
//! (or showing its heal number on you) while you wear it, a hit on you just before, your life at or below the item's
//! line in the moments before, and the item's cooldown over since the last one counted. Each is marked on the
//! dungeon visit and written to the app log.

use crate::dungeon_visits::DungeonVisits;
use lg_world::{World, stats};
use std::collections::{HashMap, VecDeque};

/// The hit, the life and the heal number belong to the proc within this long.
const LOOK_BACK_MS: i64 = 1500;
const MIN_HIT: i32 = 2;

/// A condition's bit in your status, by its name in the game data (None: one the app does not read).
fn condition_bit(name: &str) -> Option<i32> {
    match name {
        "Invulnerable" => Some(0x100_0000),
        n if n.starts_with("Healing") => Some(0x2_0000),
        "Berserk" => Some(0x8_0000),
        "Armored" => Some(0x200_0000),
        _ => None,
    }
}

#[derive(Debug, Default)]
pub struct SaveProcs {
    /// When each item was last counted (its cooldown).
    last: HashMap<i32, i64>,
    /// Your status last tick.
    was: i32,
    /// Your life over the last moments: time, hp, max hp.
    life: VecDeque<(i64, i32, i32)>,
}

impl SaveProcs {
    /// The items you wear (weapon, ability, armor, ring) that save you.
    fn worn(w: &World) -> Vec<&lg_gamedata::save_procs::SaveProc> {
        let Some(me) = w.me() else { return Vec::new() };
        (0..4).filter_map(|k| me.value(stats::INVENTORY_0 + k)).filter_map(|item| w.data().save_procs.get(&item)).collect()
    }

    /// Hit just before, life low enough in the moments before (`heal`: what the game just healed, taken off your
    /// life now), the cooldown over: why not (None: it is the item's proc).
    fn why_not(&self, w: &World, p: &lg_gamedata::save_procs::SaveProc, heal: i32, now: i64) -> Option<String> {
        let me = w.me()?;
        if self.last.get(&p.item).is_some_and(|t| now - t < p.cooldown_ms) {
            return Some("still on its cooldown".into());
        }
        if !me.damage_list.iter().any(|d| d.damage > MIN_HIT && now - d.time <= LOOK_BACK_MS) {
            return Some("no hit on you just before".into());
        }
        let (hp, max) = (me.value(stats::HP).unwrap_or(0), me.value(stats::MAX_HP).unwrap_or(0));
        let lows = std::iter::once((hp - heal, max)).chain(self.life.iter().filter(|l| now - l.0 <= LOOK_BACK_MS).map(|l| (l.1, l.2)));
        let low = lows
            .into_iter()
            .any(|(h, m)| p.below_share.is_some_and(|s| m > 0 && f64::from(h) <= s * f64::from(m)) || p.below_hp.is_some_and(|b| h <= b));
        (!low).then(|| format!("your life was not low enough ({hp}/{max})"))
    }

    fn record(&mut self, w: &World, visits: &mut DungeonVisits, p: &lg_gamedata::save_procs::SaveProc, how: &str, now: i64) {
        let (hp, max) = w.me().map_or((0, 0), |me| (me.value(stats::HP).unwrap_or(0), me.value(stats::MAX_HP).unwrap_or(0)));
        crate::applog::line("procs", &format!("{} saved you: {how} at life {hp}/{max}", p.name));
        self.last.insert(p.item, now);
        visits.proc_fired(p.item, now);
    }

    /// Every tick: an item's conditions put on you.
    pub fn tick(&mut self, w: &World, visits: &mut DungeonVisits, now: i64) {
        let Some(me) = w.me() else { return };
        let cond = me.value(stats::CONDITION).unwrap_or(0);
        let (hp, max) = (me.value(stats::HP).unwrap_or(0), me.value(stats::MAX_HP).unwrap_or(0));
        for p in Self::worn(w) {
            let bits: Vec<i32> = p.effects.iter().filter_map(|e| condition_bit(e)).collect();
            if bits.is_empty() || !bits.iter().all(|b| cond & b != 0) || bits.iter().all(|b| self.was & b != 0) {
                continue;
            }
            match self.why_not(w, p, 0, now) {
                None => {
                    let p = p.clone();
                    self.record(w, visits, &p, &p.effects.join(", "), now);
                }
                Some(why) => {
                    crate::applog::line("procs", &format!("{} on you wearing the {}, not counted: {why}", p.effects.join(", "), p.name))
                }
            }
        }
        self.was = cond;
        if max > 0 {
            self.life.push_back((now, hp, max));
        }
        while self.life.front().is_some_and(|l| now - l.0 > LOOK_BACK_MS) {
            self.life.pop_front();
        }
    }

    /// The game's heal number on you: an item's heal.
    pub fn notification(&mut self, w: &World, visits: &mut DungeonVisits, n: &lg_protocol::packets::Notification, now: i64) {
        let msg = n.message.as_deref().unwrap_or("");
        let mine = w.me().is_some_and(|p| n.object_id == p.id || n.sender_object_id == p.id);
        if !mine || !msg.contains("plus_symbol") {
            return;
        }
        let flat = msg.replace(' ', "");
        let Some(amount) = flat.find("\"amount\":\"").and_then(|i| flat[i + 10..].split('"').next()?.parse::<i32>().ok()) else {
            return;
        };
        for p in Self::worn(w) {
            // its heal, or less when something cuts your healing (as the amulet's)
            let Some(heal) = p.heal.filter(|h| p.effects.is_empty() && (1..=*h).contains(&amount)) else { continue };
            match self.why_not(w, p, amount, now) {
                None => {
                    let p = p.clone();
                    self.record(w, visits, &p, &format!("+{amount} of its {heal}"), now);
                }
                Some(why) => crate::applog::line("procs", &format!("+{amount} on you wearing the {}, not counted: {why}", p.name)),
            }
        }
    }
}
