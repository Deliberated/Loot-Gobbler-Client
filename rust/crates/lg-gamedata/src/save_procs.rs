//! The items besides the Amulet of Restoration (see [`crate::amulets`]) that save you when hit low on life: an
//! `OnPlayerHitActivate` that only fires below a share of your life (`hpMinThresholdRelative`) or a number of hit
//! points (`hpMinThreshold`), with a cooldown of a minute or more (the Protective Matrices, the Reactors, the
//! Nightmatter Circlet, the Heart of the Eternal Pyre, the Amulet of Resurrection). Procs that come back within
//! seconds are left out: they fire all the time and save no one.

use crate::amulets::{attribute, display_id, objects};
use std::collections::HashMap;
use std::path::Path;

/// Shorter cooldowns are not counted as saves.
const MIN_COOLDOWN_S: f64 = 60.0;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveProc {
    pub item: i32,
    pub name: String,
    pub cooldown_ms: i64,
    /// It fires at or below this share of your life (0..1) ...
    pub below_share: Option<f64>,
    /// ... or at or below this many hit points.
    pub below_hp: Option<i32>,
    /// The conditions it puts on you (Invulnerable, Healing, Berserk: their names as the game data writes them).
    pub effects: Vec<String>,
    /// The hit points it heals at once, if it does.
    pub heal: Option<i32>,
}

/// The tag `<OnPlayerHitActivate ...>text</OnPlayerHitActivate>` each time in an object's body: (attributes, text).
fn triggers(body: &str) -> Vec<(&str, &str)> {
    const OPEN: &str = "<OnPlayerHitActivate";
    const CLOSE: &str = "</OnPlayerHitActivate>";
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = body[from..].find(OPEN) {
        let start = from + i + OPEN.len();
        let Some(tag_end) = body[start..].find('>').map(|k| start + k) else { break };
        let Some(close) = body[tag_end..].find(CLOSE).map(|k| tag_end + k) else { break };
        out.push((&body[start..tag_end], body[tag_end + 1..close].trim()));
        from = close + CLOSE.len();
    }
    out
}

/// Reads them from the objects in `text` (one of the `assets/xml` files).
pub fn parse(text: &str, out: &mut HashMap<i32, SaveProc>) {
    for (kind, id, body) in objects(text) {
        let Some(item) = i64::from_str_radix(&kind[2..], 16).ok().and_then(|v| i32::try_from(v).ok()) else { continue };
        let mut p = SaveProc {
            item,
            name: display_id(body).unwrap_or(id).to_string(),
            cooldown_ms: 0,
            below_share: None,
            below_hp: None,
            effects: Vec::new(),
            heal: None,
        };
        for (attrs, what) in triggers(body) {
            let num = |k: &str| attribute(attrs, k, None).and_then(|v| v.parse::<f64>().ok());
            let (share, hp) = (num("hpMinThresholdRelative"), num("hpMinThreshold"));
            if share.is_none() && hp.is_none() {
                continue;
            }
            let cooldown = num("cooldown").unwrap_or(0.0);
            if cooldown < MIN_COOLDOWN_S {
                continue;
            }
            p.cooldown_ms = p.cooldown_ms.max((cooldown * 1000.0) as i64);
            p.below_share = p.below_share.or(share);
            p.below_hp = p.below_hp.or(hp.map(|h| h as i32));
            match what {
                "ConditionEffectSelf" => {
                    if let Some(e) = attribute(attrs, "effect", None) {
                        p.effects.push(e.to_string());
                    }
                }
                "Heal" if attribute(attrs, "duration", None).is_none() => p.heal = num("amount").map(|a| a as i32),
                _ => {}
            }
        }
        if p.cooldown_ms > 0 && (!p.effects.is_empty() || p.heal.is_some()) {
            out.insert(item, p);
        }
    }
}

/// Reads them from every file in an `assets/xml` folder; the Amulet of Restoration's (`skip`) are left to its own
/// count.
pub fn load(xml_dir: &Path, skip: impl Fn(i32) -> bool) -> HashMap<i32, SaveProc> {
    let mut out = HashMap::new();
    let Ok(dir) = std::fs::read_dir(xml_dir) else { return out };
    for e in dir.flatten() {
        if e.path().extension().is_some_and(|x| x == "xml")
            && let Ok(b) = std::fs::read(e.path())
        {
            parse(&String::from_utf8_lossy(&b), &mut out);
        }
    }
    out.retain(|k, _| !skip(*k));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_save_procs() {
        let xml = r#"<Objects>
  <Object type="0x0485" id="Fitted Protective Matrix"><DisplayId>Fitted Protective Matrix</DisplayId>
    <OnPlayerHitActivate cooldown="180" hpMinThresholdRelative="0.5" effect="Invulnerable" duration="1.4">ConditionEffectSelf</OnPlayerHitActivate>
    <OnPlayerHitActivate cooldown="180" hpMinThresholdRelative="0.5" effect="Dazed" duration="5">GenericActivate</OnPlayerHitActivate>
  </Object>
  <Object type="0x3a2f" id="Nightmatter Circlet">
    <OnPlayerHitActivate cooldown="180" hpMinThresholdRelative="0.5" amount="300">Heal</OnPlayerHitActivate></Object>
  <Object type="0x6ea" id="Aegis Armor">
    <OnPlayerHitActivate cooldown="0" hpMinThresholdRelative="0.8" amount="5">StatBoostSelf</OnPlayerHitActivate></Object>
  <Object type="0x0487" id="Locked Reactor">
    <OnPlayerHitActivate cooldown="60" hpMinThreshold="300" amount="150" duration="5">Heal</OnPlayerHitActivate></Object>
</Objects>"#;
        let mut out = HashMap::new();
        parse(xml, &mut out);
        let m = &out[&0x485];
        assert_eq!((m.cooldown_ms, m.below_share, m.effects.clone(), m.heal), (180_000, Some(0.5), vec!["Invulnerable".to_string()], None));
        assert_eq!(out[&0x3a2f].heal, Some(300));
        assert!(!out.contains_key(&0x6ea), "a proc every few seconds is no save");
        // a heal over time shows no single number: nothing to see it by
        assert!(!out.contains_key(&0x487));
    }
}
