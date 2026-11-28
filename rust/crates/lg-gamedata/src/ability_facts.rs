//! What an ability does on one use: the damage it deals to one enemy and the life it heals, from `xml/equip.xml`'s
//! `<Activate>` lines, each growing with a stat above a minimum (`scalingStat`, `statModScalingMin`, `statMod…`).
//!
//! Most of the game's `statMod` numbers are per point of the stat (a tome's `statModAmount="1.1"`: 1.1 life per
//! WIS); a poison's and a scepter's damage are per 10 points (Lightning Scepter's `statModDamage="10"`: 1 damage
//! per WIS, as its tooltip says).

use crate::xml::{self, Element};
use std::collections::HashMap;

/// A number that grows with a stat: `base + per_point × (stat − min)` above the minimum, `times` over.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// What it is ("Poison", "Impact", "Shots"...).
    pub label: String,
    pub base: f64,
    pub per_point: f64,
    /// How many hit (shots of a spell, bursts of a nova); `times_per_point` more per stat point.
    pub times: f64,
    pub times_per_point: f64,
    /// The enemy's DEF takes from each hit (not for poison, nor for what pierces armor).
    pub def_applies: bool,
    /// The stat it grows with (as `STATS` names it: "WIS", "MAXMP"...), and above which value.
    pub stat: Option<String>,
    pub min: f64,
}

impl Part {
    /// The stat's points above the minimum (0 for a part growing with none).
    pub fn above(&self, stat: f64) -> f64 {
        if self.stat.is_some() { (stat - self.min).max(0.0) } else { 0.0 }
    }
}

/// One ability's damage and healing, and its cost.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AbilityFacts {
    /// The stat its first part grows with, and above which value (for showing).
    pub stat: Option<String>,
    pub min: f64,
    pub damage: Vec<Part>,
    pub heal: Vec<Part>,
    pub mp_cost: f64,
    /// How long what one use makes lasts (a summoned orb's), when its damage and healing are spread over it.
    pub duration: Option<f64>,
    /// Seconds between uses at the least (the game's half second unless the item says).
    pub cooldown: f64,
}

/// The stat a `scalingStat` names, as the loadout's stats are named.
fn stat_name(s: &str) -> Option<&'static str> {
    Some(match s.trim().to_uppercase().as_str() {
        "WIS" | "WISDOM" => "WIS",
        "DEX" | "DEXTERITY" => "DEX",
        "ATT" | "ATTACK" => "ATT",
        "DEF" | "DEFENSE" => "DEF",
        "SPD" | "SPEED" => "SPD",
        "VIT" | "VITALITY" => "VIT",
        "HP" | "MAXHP" | "LIFE" => "MAXHP",
        "MP" | "MAXMP" | "MANA" => "MAXMP",
        _ => return None,
    })
}

fn num(e: &Element, name: &str) -> f64 {
    e.attr_or_empty(name).trim().trim_end_matches(['f', 'F']).parse().unwrap_or(0.0)
}

/// Reads every ability with damage or healing.
pub fn parse(doc: &str) -> HashMap<i32, AbilityFacts> {
    let mut out = HashMap::new();
    let Ok(root) = xml::parse(doc) else { return out };
    for o in root.descendants("Object") {
        let id = o.attr_or_empty("type");
        let Ok(id) = i32::from_str_radix(id.trim_start_matches("0x").trim_start_matches("0X"), 16) else { continue };
        if let Some(f) = facts_of(o) {
            out.insert(id, f);
        }
    }
    out
}

fn facts_of(o: &Element) -> Option<AbilityFacts> {
    let text = |name: &str| o.child(name).map(|c| c.text_content().trim().to_string());
    let mp_cost = text("MpCost").and_then(|t| t.parse().ok())?;
    let cooldown = text("Cooldown").and_then(|t| t.parse().ok()).unwrap_or(0.5);
    // the item's own shot (spells, quivers, stars)
    let shot = o.child("Projectile").map(|p| {
        let n = |name: &str| p.child(name).and_then(|c| c.text_content().trim().parse::<f64>().ok()).unwrap_or(0.0);
        ((n("MinDamage") + n("MaxDamage")) / 2.0, p.child("ArmorPiercing").is_some())
    });
    let num_projectiles = text("NumProjectiles").and_then(|t| t.parse::<f64>().ok()).unwrap_or(1.0);
    let mut f = AbilityFacts { mp_cost, cooldown, ..Default::default() };
    let part = |label: &str, base: f64, per_point: f64, def_applies: bool| Part {
        label: label.into(),
        base,
        per_point,
        times: 1.0,
        times_per_point: 0.0,
        def_applies,
        stat: None,
        min: 0.0,
    };
    // only the ability's own uses (not what it does when worn, hit or switched)
    for a in o.children().filter(|c| c.name == "Activate") {
        let kind = a.text_content();
        let kind = kind.trim();
        let stat = stat_name(a.attr_or_empty("scalingStat")).map(str::to_string);
        let min = a.attr("statModScalingMin").map_or(50.0, |_| num(a, "statModScalingMin"));
        if f.stat.is_none() && stat.is_some() {
            (f.stat, f.min) = (stat.clone(), min);
        }
        let (had_damage, had_heal) = (f.damage.len(), f.heal.len());
        match kind {
            "Shoot" | "ShurikenAbility" => {
                if let Some((avg, pierce)) = shot {
                    let mut p = part("Shots", avg, num(a, "statModDamage"), !pierce);
                    p.times = num_projectiles;
                    f.damage.push(p);
                }
            }
            "BulletNova" => {
                if let Some((avg, pierce)) = shot {
                    let mut p = part("Shots", avg, num(a, "statModDamage"), !pierce);
                    p.times = a.attr("numShots").map_or(20.0, |_| num(a, "numShots"));
                    p.times_per_point = num(a, "statModNumShots");
                    f.damage.push(p);
                }
            }
            "PoisonGrenade" => {
                f.damage.push(part("Impact", num(a, "impactDamage"), num(a, "statModImpactDamage") / 10.0, false));
                f.damage.push(part("Poison", num(a, "totalDamage"), num(a, "statModDamage") / 10.0, false));
            }
            "Lightning" => f.damage.push(part("Lightning", num(a, "totalDamage"), num(a, "statModDamage") / 10.0, true)),
            "DamageNova" => {
                let mut p = part("Nova", (num(a, "minDamage") + num(a, "maxDamage")) / 2.0, num(a, "statModDamage"), true);
                p.times = num(a, "activationCount").max(1.0);
                f.damage.push(p);
            }
            "DetonateHex" => f.damage.push(part("Blast", num(a, "baseDamage"), num(a, "statModBaseDamage"), true)),
            "VampireBlast" => {
                f.damage.push(part("Blast", num(a, "totalDamage"), 0.0, num(a, "ignoreDef") <= 0.0));
                if num(a, "heal") > 0.0 {
                    f.heal.push(part("Heal", num(a, "heal"), 0.0, false));
                }
            }
            "Trap" => {
                let bombs = num(a, "bombDamage") * num(a, "bombCount").max(1.0);
                f.damage.push(part("Trap", num(a, "totalDamage") + bombs, 0.0, true));
            }
            "Heal" => f.heal.push(part("Heal", num(a, "amount"), num(a, "statModAmount"), false)),
            "HealNova" => {
                let (base, per) = if a.attr("amount").is_some() {
                    (num(a, "amount"), num(a, "statModAmount"))
                } else {
                    (num(a, "damage"), num(a, "statModDamage"))
                };
                f.heal.push(part("Heal", base, per, false));
            }
            "ConditionEffectAura" | "ConditionEffectSelf" if a.attr("effect") == Some("Healing") && a.attr("amount").is_some() => {
                f.heal.push(part("Healing", num(a, "amount"), num(a, "statModAmount"), false));
            }
            _ => {}
        }
        // what this line made grows with its own stat
        for p in f.damage[had_damage..].iter_mut().chain(f.heal[had_heal..].iter_mut()) {
            (p.stat, p.min) = (stat.clone(), min);
        }
    }
    // what a use summons (an orb, a totem) says what it does only in the tooltip
    if f.damage.is_empty() && f.heal.is_empty() {
        summoned(o, &mut f);
    }
    (!f.damage.is_empty() || !f.heal.is_empty()).then_some(f)
}

/// The tooltip's lines of what a use summons: "250 damage every 0.6 seconds", "Healing [65/s]", and how long it
/// lasts ("Orb Duration: 6 seconds", or "... for 5 seconds"). Lines of what happens when hit, on other gear worn or
/// by chance are not the ability's.
fn summoned(o: &Element, f: &mut AbilityFacts) {
    let summons = o
        .children()
        .filter(|c| c.name == "Activate")
        .any(|a| matches!(a.text_content().trim(), "Pet" | "SummonPet" | "CreateObject" | "Create" | "ObjectToss" | "SpawnCreep"));
    let Some(extra) = o.child("ExtraTooltipData") else { return };
    if !summons {
        return;
    }
    let mut duration = None;
    let (mut dps, mut hps) = (Vec::new(), None);
    for e in extra.children().filter(|c| c.name == "EffectInfo") {
        let name = e.attr_or_empty("name");
        let d = e.attr_or_empty("description");
        let low = d.to_lowercase();
        let passive = ["on taking damage", "on hit", "when under", "chance", "your weapon", "with "]
            .iter()
            .any(|w| low.starts_with(w) || name.to_lowercase().starts_with(w) || low.contains("% chance"));
        if passive || name.to_lowercase().contains("inner") {
            continue;
        }
        if name.to_lowercase().contains("duration") {
            duration = first_number(d);
            continue;
        }
        if let Some(rate) = damage_rate(&low) {
            dps.push((if name.is_empty() { "Summon".to_string() } else { name.to_string() }, rate));
            if let Some(t) = for_seconds(&low) {
                duration.get_or_insert(t);
            }
        }
        if hps.is_none()
            && let Some(i) = low.find("healing [")
        {
            hps = first_number(&low[i + 9..]).map(|h| (if name.is_empty() { "Healing".to_string() } else { name.to_string() }, h));
        }
    }
    let Some(t) = duration.filter(|t| *t > 0.0) else { return };
    let part = |label: String, per_second: f64| Part {
        label,
        base: per_second * t,
        per_point: 0.0,
        times: 1.0,
        times_per_point: 0.0,
        // the tooltip's numbers as they are
        def_applies: false,
        stat: None,
        min: 0.0,
    };
    for (label, rate) in dps {
        f.damage.push(part(label, rate));
    }
    if let Some((label, h)) = hps {
        f.heal.push(part(label, h));
    }
    f.duration = Some(t);
}

/// The first number in a text ("6 seconds": 6).
fn first_number(s: &str) -> Option<f64> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let n: String = s[start..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    n.trim_end_matches('.').parse().ok()
}

/// Damage a second from "N damage ... every X seconds" (or "each second"); "a-b" counts as its middle.
fn damage_rate(low: &str) -> Option<f64> {
    let at = low.find("damage")?;
    // the amount: the number just before "damage" (past "armor piercing")
    let before = low[..at].trim_end().trim_end_matches("armor piercing").trim_end();
    let token = before.rsplit(' ').next()?;
    let amount = match token.split_once('-') {
        Some((a, b)) => (a.parse::<f64>().ok()? + b.parse::<f64>().ok()?) / 2.0,
        None => token.parse().ok()?,
    };
    let rest = &low[at..];
    let every = if let Some(i) = rest.find("every ") {
        first_number(&rest[i + 6..]).unwrap_or(1.0)
    } else if rest.contains("each second") || rest.contains("per second") {
        1.0
    } else {
        return None;
    };
    (every > 0.0).then(|| amount / every)
}

/// "for 5 seconds" after the damage.
fn for_seconds(low: &str) -> Option<f64> {
    let i = low.rfind(" for ")?;
    let rest = &low[i + 5..];
    rest.contains("second").then(|| first_number(rest)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = r#"<Objects>
  <Object type="0xa2e" id="Fire Spray Spell"><SlotType>11</SlotType>
    <Projectile><MinDamage>20</MinDamage><MaxDamage>25</MaxDamage></Projectile>
    <MpCost>20</MpCost>
    <Activate numShots="16" scalingStat="WIS" statModScalingMin="42" statModDamage="0.5" statModNumShots="0.0667">BulletNova</Activate>
  </Object>
  <Object type="0x10" id="Toxin"><MpCost>120</MpCost>
    <Activate impactDamage="150" totalDamage="900" scalingStat="DEX" statModScalingMin="70" statModDamage="130" statModImpactDamage="0">PoisonGrenade</Activate>
  </Object>
  <Object type="0x11" id="Tome"><MpCost>100</MpCost><Cooldown>2</Cooldown>
    <Activate amount="160" statModAmount="1.1" scalingStat="WIS" statModScalingMin="70">Heal</Activate>
  </Object>
  <Object type="0x12" id="Cloak"><MpCost>90</MpCost><Activate>Sneak</Activate></Object>
</Objects>"#;

    #[test]
    fn reads_what_a_use_summons() {
        let doc = r#"<Objects><Object id="AoOTome" type="0x52eb"><MpCost>160</MpCost><Cooldown>1</Cooldown>
    <ExtraTooltipData>
      <EffectInfo description="Healing [65/s] on allies within 7.50 sqrs" name="Holy Orb" />
      <EffectInfo description="Healing [80/s]" name="Inner Effect" />
      <EffectInfo description="Zaps enemies for 250 damage every 0.6 seconds within 7.5 sqrs" name="Darkness Orb" />
      <EffectInfo description="Zaps twice as much" name="Inner Effect" />
      <EffectInfo description="6 seconds" name="Orb Duration" />
      <EffectInfo description="10% chance to spawn a tree that deals 50 damage every 0.2 seconds." name="On Taking Damage" />
    </ExtraTooltipData>
    <Activate objectId="AoOTomeHelper">Pet</Activate></Object></Objects>"#;
        let t = &parse(doc)[&0x52eb];
        assert_eq!(t.duration, Some(6.0));
        assert_eq!(t.damage.len(), 1);
        assert!((t.damage[0].base - 2500.0).abs() < 1e-9, "250 every 0.6 s for 6 s");
        assert_eq!(t.heal[0].base, 390.0);
        assert_eq!(damage_rate("deals 400-600 damage each second within 6 tiles"), Some(500.0));
        assert_eq!(damage_rate("deal 60-80 armor piercing damage every 0.4 seconds"), Some(175.0));
    }

    #[test]
    fn reads_damage_and_healing() {
        let all = parse(DOC);
        let spell = &all[&0xa2e];
        assert_eq!((spell.stat.as_deref(), spell.min, spell.mp_cost, spell.cooldown), (Some("WIS"), 42.0, 20.0, 0.5));
        assert_eq!(spell.damage[0].base, 22.5);
        assert_eq!((spell.damage[0].times, spell.damage[0].times_per_point), (16.0, 0.0667));
        let toxin = &all[&0x10];
        assert_eq!(toxin.damage[1].per_point, 13.0, "a poison's per 10 points");
        assert!(!toxin.damage[1].def_applies);
        let tome = &all[&0x11];
        assert_eq!((tome.heal[0].base, tome.heal[0].per_point, tome.cooldown), (160.0, 1.1, 2.0));
        assert!(!all.contains_key(&0x12), "no damage or healing");
    }
}
