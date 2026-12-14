//! Game mode runs (Java: `lootgobbler.Upe`): characters played with only what they find themselves (UPE, PPE and
//! their variants). Every item a character holds gets an origin when it arrives (its starting gear, a loot bag,
//! crafted from clean things, the vault, a trade, a reward, unknown); only a proven violation breaks a run.
//!
//! Not yet: the guild trade check with the Loot Gobbler server (trades stay "checking"), syncing, the file, the app
//! log lines.

use lg_gamedata::GameData;
use std::collections::HashMap;

pub const STARTER: &str = "S";
pub const DROP: &str = "D";
pub const CRAFTED: &str = "C";
pub const VAULT: &str = "V";
pub const TRADE: &str = "T";
pub const FORGED_TAINTED: &str = "F";
pub const REWARD: &str = "B";
pub const UNKNOWN: &str = "U";
pub const GUILD: &str = "G";
pub const CHECKING: &str = "P";
pub const PPE: &str = "PPE";
pub const UPE: &str = "UPE";
pub const PUPE: &str = "PUPE";
pub const STPE: &str = "STPE";
pub const SHINY_UPE: &str = "ShinyUPE";
pub const DIVINE_PE: &str = "DivinePE";
/// C-UPE: untiered items of one colour group; saved with the group picked, `CUPE:PurplePink` (`gCUPE:PurplePink` its
/// guild version).
pub const CUPE: &str = "CUPE";
pub const MODES: [&str; 12] =
    ["PPE", "gPPE", "UPE", "gUPE", "PUPE", "gPUPE", "STPE", "gSTPE", "ShinyUPE", "gShinyUPE", "DivinePE", "gDivinePE"];
const CONTEXT_MS: i64 = 10_000;
const KEEP_LEFT_MS: i64 = 180 * 24 * 60 * 60 * 1000;
const KEEP_TRADES_MS: i64 = 30 * 24 * 60 * 60 * 1000;
const LOADOUT: usize = 4;

pub fn guild(mode: &str) -> bool {
    mode.starts_with('g')
}

pub fn base(mode: &str) -> &str {
    if guild(mode) { &mode[1..] } else { mode }
}

/// The mode's kind: its base without a C-UPE's colour.
pub fn kind(mode: &str) -> &str {
    let b = base(mode);
    b.split_once(':').map_or(b, |(k, _)| k)
}

/// A C-UPE's colour group (None for other modes, or a C-UPE not given one yet).
pub fn colour(mode: &str) -> Option<&'static lg_gamedata::colours::Group> {
    if kind(mode) != CUPE {
        return None;
    }
    base(mode).split_once(':').and_then(|(_, c)| lg_gamedata::colours::Group::by_code(c))
}

/// The C-UPE of this colour group, with or without its guild version.
pub fn with_colour(guild_version: bool, g: &lg_gamedata::colours::Group) -> String {
    format!("{}{CUPE}:{}", if guild_version { "g" } else { "" }, g.code)
}

/// A C-UPE in a colour of your own, a spot on the colour circle: `CUPE:Own:<hue>:<within>:<r %>:<shade %>` (the older
/// `CUPE:Own:<hue>:<within>`: by hue alone, black -1 and white 361).
pub fn own(mode: &str) -> Option<lg_gamedata::colours::Own> {
    if kind(mode) != CUPE {
        return None;
    }
    let parts: Vec<f32> = base(mode).strip_prefix("CUPE:Own:")?.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts[..] {
        [hue, within, r, shade] => Some(lg_gamedata::colours::Own { hue, within, r: r / 100.0, shade: shade / 100.0 }),
        [h, within] if h < 0.0 => Some(lg_gamedata::colours::Own { hue: 0.0, within, r: 1.0, shade: 0.1 }),
        [h, within] if h > 360.0 => Some(lg_gamedata::colours::Own { hue: 0.0, within, r: 0.04, shade: 0.1 }),
        [hue, within] => Some(lg_gamedata::colours::Own { hue, within, r: 0.5, shade: 1.0 }),
        _ => None,
    }
}

/// The C-UPE in a colour of your own, with or without its guild version.
pub fn with_own(guild_version: bool, o: &lg_gamedata::colours::Own) -> String {
    format!(
        "{}{CUPE}:Own:{}:{}:{}:{}",
        if guild_version { "g" } else { "" },
        o.hue.round() as i32,
        o.within.round() as i32,
        (o.r * 100.0).round() as i32,
        (o.shade * 100.0).round() as i32
    )
}

/// A mode a run can be in: one of [`MODES`], or a C-UPE with its colour (a group, or one of your own).
pub fn known(mode: &str) -> bool {
    MODES.contains(&mode) || colour(mode).is_some() || own(mode).is_some()
}

/// A mode's name as shown: the variants as `<letter>-UPE` / `<letters>-PE`, the guild version marked at the UPE or
/// PE (P-gUPE, ST-gPE; gUPE, gPPE). The codes saved stay as they were.
pub fn label(mode: &str) -> String {
    let g = if guild(mode) { "g" } else { "" };
    match kind(mode) {
        CUPE => format!("C-{g}UPE"),
        PUPE => format!("P-{g}UPE"),
        STPE => format!("ST-{g}PE"),
        SHINY_UPE => format!("S-{g}UPE"),
        DIVINE_PE => format!("D-{g}PE"),
        b => format!("{g}{b}"),
    }
}

/// A run's mode in words: its name, a C-UPE's colour after it ("C-UPE · Red").
pub fn named(mode: &str) -> String {
    if let Some(o) = own(mode) {
        return format!("{} · your colour ({})", label(mode), own_words(&o));
    }
    match colour(mode) {
        Some(g) => format!("{} · {}", label(mode), g.label),
        None => label(mode),
    }
}

/// A colour of your own in words: "200° ±20°, mid shade" (white, black near the middle and the rim).
pub fn own_words(o: &lg_gamedata::colours::Own) -> String {
    if o.r < 0.12 {
        return "white".into();
    }
    if o.r > 0.9 {
        return "black".into();
    }
    let shade = match o.r {
        r if r < 0.33 => "light",
        r if r < 0.58 => "pure",
        _ => "dark",
    };
    format!("{}° ±{}°, {shade}", o.hue.round(), o.within.round())
}

/// PPE or UPE (Java `category`).
pub fn category(mode: &str) -> &str {
    let k = kind(mode);
    if UPE_VARIANTS.contains(&k) { "UPE" } else { k }
}

/// The mode of this base, with or without its guild version (Java `withGuild`).
pub fn with_guild(mode: &str, guild: bool) -> String {
    let b = base(mode);
    if guild { format!("g{b}") } else { b.to_string() }
}

pub const UPE_VARIANTS: [&str; 6] = ["UPE", "PUPE", "STPE", "ShinyUPE", "DivinePE", "CUPE"];

/// A category or mode as the Game Modes tab explains it (Java `ModeInfo`).
pub struct ModeInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    /// What the loadout may hold; the rules all share follow ([`OWN_RULES`]).
    pub first_rule: &'static str,
}

/// What every mode asks before a run may start.
pub const PREREQUISITE: &str = "A run can start only on a fresh character the sniffer saw from its creation, created with upgrades disabled: a tier 0 weapon, ability and armor. That starting gear never counts against the rules.";

/// The categories, for the list on the left.
pub const CATEGORY_INFO: [ModeInfo; 2] = [
    ModeInfo {
        code: "PPE",
        name: "Pet Player Experience",
        summary: "Play with nothing but what the character finds itself: any tier, from its own drops.",
        first_rule: "",
    },
    ModeInfo {
        code: "UPE",
        name: "Untiered Player Experience",
        summary: "Like a PPE, but the loadout holds untiered gear only: UT and ST, or stricter (pure: UT only, ST, shiny), or divine gear of any tier.",
        first_rule: "",
    },
];

/// The rules every mode shares: where things may come from.
pub const OWN_RULES: [&str; 7] = [
    "Whatever is equipped came out of a loot bag during the run, or was forged from such things (ST set tokens and pieces included).",
    "Nothing from the vault: vault chest, gift chest, potion storage, spoils and materials may be carried, but never equipped.",
    "Stat potions only from drops: none from the vault, the potion storage or other players.",
    "Loot boosts (Loot Drop and Loot Tier Potions, drop rate and enchanted drop boosts) only if gathered in the run. Oryx runes, experience boosts and other items are free to use.",
    "No trading (the guild version allows trades with guild mates). Nothing bought in the shop, no daily login rewards, reward chests or battle pass milestones in the loadout.",
    "Tinkerer quests count if everything handed in came from this run; battle pass missions if they began at 0 with this character and it solved them alone. Their rewards may be taken from the gift chest once.",
    "Anything the sniffer could not see keeps the benefit of the doubt, unless the vault records prove otherwise.",
];

/// What the guild version adds.
pub const GUILD_RULES: [&str; 5] = [
    "Trading is allowed with guild mates of your Loot Gobbler guild who play a guild mode themselves (gPPE, gUPE, P-gUPE, ST-gPE...).",
    "Only items gathered in the run may change hands: dropped, crafted from the run's own things, or traded in from another guild run.",
    "Both sides need Loot Gobbler running: each reports the trade to the server and checks the other's report, where the partner's run got the items. Until it arrives, items from the trade are marked as checking; without a fitting report within 5 minutes the trade is illegal and the run is lost.",
    "Trading with anyone else (a run without the guild version, other Loot Gobbler friends, players without Loot Gobbler) loses the run.",
    "A run may switch its guild version off again as long as it never equipped or used an item traded from a guild mate.",
];

/// What playing without a pet adds.
pub const NO_PET_RULES: [&str; 1] = [
    "No pet may follow the character, from its creation to the end of the run. Loot Gobbler sees the pets in the character list at each login; a pet there loses the run.",
];

/// Each mode without its guild part.
pub const MODE_INFO: [ModeInfo; 7] = [
    ModeInfo {
        code: "PPE",
        name: "Pet Player Experience",
        summary: "Any tier is fine, as long as the character found it itself.",
        first_rule: "The loadout may hold items of any tier, if they came from the run itself.",
    },
    ModeInfo {
        code: "UPE",
        name: "Untiered Player Experience",
        summary: "Untiered gear from the character's own drops.",
        first_rule: "The loadout (weapon, ability, armor, ring) holds only UT and ST items, besides the starting gear.",
    },
    ModeInfo {
        code: "PUPE",
        name: "Pure UPE",
        summary: "Only untiered (UT) items in the loadout: no set items.",
        first_rule: "The loadout holds only UT items, besides the starting gear: no ST, no tiered items.",
    },
    ModeInfo {
        code: "STPE",
        name: "ST Player Experience",
        summary: "Only set gear (ST) in the loadout.",
        first_rule: "The loadout holds only ST items, besides the starting gear.",
    },
    ModeInfo {
        code: "ShinyUPE",
        name: "Shiny UPE",
        summary: "Only shiny UT items in the loadout.",
        first_rule: "The loadout holds only shiny UT items, besides the starting gear (ST items have no shiny versions).",
    },
    ModeInfo {
        code: "DivinePE",
        name: "Divine Player Experience",
        summary: "Only divine items (four enchantment slots) in the loadout, of any tier.",
        first_rule: "The loadout holds only divine items (four enchantment slots), of any tier, besides the starting gear.",
    },
    ModeInfo {
        code: "CUPE",
        name: "Colored Untiered Player Experience",
        summary: "UT items of one colour in the loadout, picked when the run starts.",
        first_rule: "The loadout holds only UT items of the run's colour, besides the starting gear: no ST, no tiered items. An item's colour is the strongest colour in its picture (shiny items their own; swords, daggers and katanas their blade's).",
    },
];

/// The info of a mode (its base); unknown: UPE's (Java `info`).
pub fn info(mode: &str) -> &'static ModeInfo {
    let k = kind(mode);
    MODE_INFO.iter().find(|m| m.code == k).unwrap_or(&MODE_INFO[1])
}

fn tainted(o: &str) -> bool {
    [VAULT, TRADE, FORGED_TAINTED, REWARD].contains(&o)
}

fn tainted_in(o: &str, mode: &str) -> bool {
    if o == GUILD {
        return !guild(mode);
    }
    o == CHECKING || tainted(o)
}

fn own_for_trade(o: &str) -> bool {
    [DROP, CRAFTED, GUILD, STARTER].contains(&o)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gathered {
    pub item: i32,
    pub enchants: Option<Vec<i32>>,
    pub at: i64,
    pub how: String,
    pub r#where: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeItem {
    pub item: i32,
    pub enchants: Option<Vec<i32>>,
    pub clean: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub at: i64,
    pub char_id: i32,
    pub me: String,
    pub partner: String,
    pub mode: String,
    pub standing: bool,
    pub gave: Vec<TradeItem>,
    pub got: Vec<TradeItem>,
    pub status: String,
    pub why: Option<String>,
}

/// A run (Java: `Upe.Run`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub char_id: i32,
    pub mode: String,
    pub fresh: bool,
    pub marked: bool,
    pub marked_at: i64,
    pub broken: Option<String>,
    pub broken_at: i64,
    pub notes: Vec<String>,
    pub last_seen: i64,
    pub items: Vec<i32>,
    pub enchants: Vec<Option<Vec<i32>>>,
    pub origin: Vec<String>,
    pub since: Vec<i64>,
    pub level: i32,
    pub base_stats: Option<[i32; 8]>,
    pub allowed: Vec<Vec<i32>>,
    pub gathered: Vec<Gathered>,
    pub guild_locked: bool,
    pub trades: Vec<Trade>,
    pub t0_start: Option<bool>,
    pub pet: bool,
    pub no_pet: bool,
    /// A C-UPE in a colour of your own: the items that fitted it when the run started, its only items.
    pub palette: Vec<i32>,
}

/// Java `repair`, at loading: old modes renamed, then the per-slot arrays the length of the slots.
fn load_repair(run: &mut Run, mode_missing: bool) {
    if mode_missing || run.mode.trim().is_empty() {
        run.mode = UPE.into(); // runs from before there were modes
    }
    if run.mode == "NPE" {
        run.mode = PPE.into(); // NPE is a PPE without a pet now
        run.no_pet = true;
    }
    repair(run);
}

fn read_run(v: &lg_world::json::Json) -> Result<(Run, bool), crate::java::Thrown> {
    use crate::gson;
    use crate::java::Thrown;
    use lg_world::json::Json;
    let v = gson::object(v)?;
    let mut r = Run::new(0);
    let ints_or = |k: &str| gson::ints(v.get(k)).map(|x| x.map(Option::unwrap_or_default));
    if let Some(x) = gson::int(v.get("charId"))? {
        r.char_id = x;
    }
    let mut mode_missing = false;
    if let Some(x) = gson::string(v.get("mode"))? {
        match x {
            Some(m) => r.mode = m,
            None => mode_missing = true,
        }
    }
    for (f, k) in [
        (&mut r.fresh, "fresh"),
        (&mut r.marked, "marked"),
        (&mut r.guild_locked, "guildLocked"),
        (&mut r.pet, "pet"),
        (&mut r.no_pet, "noPet"),
    ] {
        if let Some(x) = gson::boolean(v.get(k))? {
            *f = x;
        }
    }
    for (f, k) in [(&mut r.marked_at, "markedAt"), (&mut r.broken_at, "brokenAt"), (&mut r.last_seen, "lastSeen")] {
        if let Some(x) = gson::long(v.get(k))? {
            *f = x;
        }
    }
    if let Some(x) = gson::string(v.get("broken"))? {
        r.broken = x;
    }
    if let Some(x) = gson::list(v.get("notes"), |n| gson::string(Some(n)).map(|s| s.flatten().unwrap_or_default()))? {
        r.notes = x.map(|l| l.into_iter().flatten().collect()).unwrap_or_default();
    }
    if let Some(x) = ints_or("items")? {
        r.items = x;
    }
    if let Some(x) = gson::ints2(v.get("enchants"))? {
        r.enchants = x.unwrap_or_default();
    }
    if let Some(x) = gson::list(v.get("origin"), |n| gson::string(Some(n)).map(|s| s.flatten().unwrap_or_default()))? {
        r.origin = x.map(|l| l.into_iter().map(Option::unwrap_or_default).collect()).unwrap_or_default();
    }
    if let Some(x) = gson::list(v.get("since"), |n| gson::long(Some(n))?.ok_or(Thrown))? {
        r.since = x.map(|l| l.into_iter().map(|i| i.unwrap_or(0)).collect()).unwrap_or_default();
    }
    if let Some(x) = gson::int(v.get("level"))? {
        r.level = x;
    }
    if let Some(x) = gson::ints(v.get("baseStats"))? {
        r.base_stats = x.and_then(|b| <[i32; 8]>::try_from(b).ok());
    }
    if let Some(x) = gson::ints2(v.get("allowed"))? {
        r.allowed = x.map(|l| l.into_iter().flatten().collect()).unwrap_or_default();
    }
    if let Some(x) = gson::objects(v.get("gathered"), |g| {
        let g = gson::object(g)?;
        Ok(Gathered {
            item: gson::int(g.get("item"))?.unwrap_or(0),
            enchants: gson::ints(g.get("enchants"))?.flatten(),
            at: gson::long(g.get("at"))?.unwrap_or(0),
            how: gson::string(g.get("how"))?.flatten().unwrap_or_default(),
            r#where: gson::string(g.get("where"))?.map_or(String::new(), Option::unwrap_or_default),
        })
    })? {
        r.gathered = x;
    }
    let item = |t: &Json| -> Result<TradeItem, Thrown> {
        let t = gson::object(t)?;
        Ok(TradeItem {
            item: gson::int(t.get("item"))?.unwrap_or(0),
            enchants: gson::ints(t.get("enchants"))?.flatten(),
            clean: gson::boolean(t.get("clean"))?.unwrap_or(false),
        })
    };
    if let Some(x) = gson::objects(v.get("trades"), |t| {
        let t = gson::object(t)?;
        let st = |k: &str, d: &str| gson::string(t.get(k)).map(|s| s.map_or(d.to_string(), Option::unwrap_or_default));
        Ok(Trade {
            at: gson::long(t.get("at"))?.unwrap_or(0),
            char_id: gson::int(t.get("charId"))?.unwrap_or(0),
            me: st("me", "")?,
            partner: st("partner", "")?,
            mode: st("mode", "gUPE")?,
            standing: gson::boolean(t.get("standing"))?.unwrap_or(false),
            gave: gson::objects(t.get("gave"), item)?.unwrap_or_default(),
            got: gson::objects(t.get("got"), item)?.unwrap_or_default(),
            status: st("status", CHECKING)?,
            why: gson::string(t.get("why"))?.flatten(),
        })
    })? {
        r.trades = x;
    }
    r.t0_start = gson::boolean(v.get("t0Start"))?;
    if let Some(x) = ints_or("palette")? {
        r.palette = x;
    }
    Ok((r, mode_missing))
}

impl Run {
    fn new(char_id: i32) -> Run {
        Run {
            char_id,
            mode: UPE.into(),
            fresh: false,
            marked: false,
            marked_at: 0,
            broken: None,
            broken_at: 0,
            notes: Vec::new(),
            last_seen: 0,
            items: Vec::new(),
            enchants: Vec::new(),
            origin: Vec::new(),
            since: Vec::new(),
            level: 0,
            base_stats: None,
            allowed: Vec::new(),
            gathered: Vec::new(),
            guild_locked: false,
            trades: Vec::new(),
            t0_start: None,
            pet: false,
            no_pet: false,
            palette: Vec::new(),
        }
    }

    pub fn eligible(&self) -> bool {
        self.fresh && self.t0_start != Some(false)
    }

    pub fn standing(&self) -> bool {
        self.broken.is_none() && (self.marked || self.eligible())
    }

    pub fn potential(&self) -> bool {
        self.eligible() && !self.marked && self.broken.is_none()
    }

    pub fn can_start(&self, mode: &str, no_pet: bool) -> bool {
        self.potential() && known(mode) && !(no_pet && self.pet)
    }

    fn origin_at(&self, slot: i32) -> String {
        usize::try_from(slot).ok().and_then(|s| self.origin.get(s)).cloned().unwrap_or(UNKNOWN.into())
    }
}

/// An item that left a vault while nobody watched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub item: i32,
    pub enchants: Vec<i32>,
    pub from: i64,
    pub to: i64,
    pub vault: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionRun {
    pub char_id: i32,
    pub from_zero: bool,
    pub clean: bool,
    pub started_at: i64,
}

#[derive(Debug, Clone)]
struct Pending {
    char_id: i32,
    slot: i32,
    item: i32,
    origin: String,
    at: i64,
    gain: bool,
}

/// Java `Upe`.
#[derive(Debug)]
pub struct Upe {
    pub runs: HashMap<i32, Run>,
    /// The runs' and mission runs' keys in the order put (for Java's `HashMap` order).
    pub(crate) run_keys: Vec<i32>,
    pub(crate) mission_keys: Vec<String>,
    /// Loaded from a file: Gson's maps keep the file's order.
    pub(crate) runs_linked: bool,
    pub left: Vec<Left>,
    pub missions: HashMap<String, MissionRun>,
    pending: Vec<Pending>,
    forged_at: i64,
    traded_at: i64,
    reward_at: i64,
    quest_at: i64,
    quest_origin: String,
    quest_parts: HashMap<i32, Vec<(i32, bool)>>,
    forged_origin: String,
    forge_inputs: Vec<String>,
    forge_mode: String,
    in_vault_map: bool,
    r#where: String,
    trade_partner: String,
    my_trade: Vec<i32>,
    their_trade: Vec<i32>,
    my_trade_ench: Vec<Option<Vec<i32>>>,
    their_trade_ench: Vec<Option<Vec<i32>>>,
    my_offer: Vec<bool>,
    their_offer: Vec<bool>,
    last_quest: i32,
    last_quest_part: Option<(i32, bool)>,
    last_rewards: Vec<i32>,
    last_choice: bool,
    pub dirty: bool,
    /// A change the guild should see right away (Java `ServerSync.uploadSoon`), for the sync to take.
    pub soon: bool,
}

impl Default for Upe {
    fn default() -> Self {
        Upe {
            runs: HashMap::new(),
            run_keys: Vec::new(),
            mission_keys: Vec::new(),
            runs_linked: false,
            left: Vec::new(),
            missions: HashMap::new(),
            pending: Vec::new(),
            forged_at: 0,
            traded_at: 0,
            reward_at: 0,
            quest_at: 0,
            quest_origin: CRAFTED.into(),
            quest_parts: HashMap::new(),
            forged_origin: CRAFTED.into(),
            forge_inputs: Vec::new(),
            forge_mode: UPE.into(),
            in_vault_map: false,
            r#where: String::new(),
            trade_partner: String::new(),
            my_trade: Vec::new(),
            their_trade: Vec::new(),
            my_trade_ench: Vec::new(),
            their_trade_ench: Vec::new(),
            my_offer: Vec::new(),
            their_offer: Vec::new(),
            last_quest: 0,
            last_quest_part: None,
            last_rewards: Vec::new(),
            last_choice: false,
            dirty: false,
            soon: false,
        }
    }
}

/// What the rules need to know of the items (Java: `Upe.Items` on the game data).
struct Items<'a>(&'a GameData);

impl Items<'_> {
    fn untiered(&self, id: i32) -> bool {
        self.0.items.item(id).is_some_and(|i| i.is_ut() || i.is_st())
    }
    fn name(&self, id: i32) -> String {
        match self.0.items.item(id) {
            Some(i) if !i.name.trim().is_empty() => i.name.clone(),
            _ => format!("item {id}"),
        }
    }
    /// Java `StatPotion`: the stat (0 life ... 7 wisdom) of a stat potion, -1 if none.
    fn potion_stat(&self, id: i32) -> i32 {
        const POTIONS: [[i32; 3]; 8] = [
            [2793, 9070, 5471],
            [2794, 9071, 5472],
            [2591, 9064, 5465],
            [2592, 9065, 5466],
            [2593, 9066, 5467],
            [2636, 9069, 5470],
            [2612, 9067, 5468],
            [2613, 9068, 5469],
        ];
        POTIONS.iter().position(|p| p.contains(&id)).map_or(-1, |i| i as i32)
    }
    fn loot_boost(&self, id: i32) -> bool {
        self.0.items.item(id).is_some_and(|i| i.loot_boost)
    }
    fn st(&self, id: i32) -> bool {
        self.0.items.item(id).is_some_and(|i| i.is_st())
    }
    fn shiny(&self, id: i32) -> bool {
        self.0.items.item(id).is_some_and(|i| i.is_shiny())
    }
    fn tier(&self, id: i32) -> i32 {
        match self.0.items.item(id) {
            Some(i) if !i.is_ut() && !i.is_st() => i.tier.trim().parse().unwrap_or(-1),
            _ => -1,
        }
    }
}

fn sorted(a: Option<&Vec<i32>>) -> Vec<i32> {
    let mut c = a.cloned().unwrap_or_default();
    c.sort_unstable();
    c
}

fn key(item: i32, ench: &[i32]) -> String {
    let mut s = ench.to_vec();
    s.sort_unstable();
    format!("{item}:[{}]", s.iter().map(i32::to_string).collect::<Vec<_>>().join(", "))
}

fn vault_name(v: &str) -> &'static str {
    if v == crate::holdings::SEASONAL_VAULT { "seasonal vault" } else { "vault" }
}

/// Java `Upe.describe`: what a run is, in words.
pub fn describe(zone: &crate::localtime::Zone, run: Option<&Run>) -> String {
    let Some(run) = run.filter(|r| r.fresh || r.marked) else {
        return "Not eligible for a game mode: the sniffer did not see this character from its creation".into();
    };
    let mut sb = String::new();
    if let Some(b) = &run.broken {
        sb += &format!("{} lost {}: {b}", label(&run.mode), date(zone, run.broken_at));
    } else if run.marked {
        sb += &format!(
            "{}{}, followed since the character was created",
            label(&run.mode),
            if run.no_pet { " run without a pet" } else { " run" }
        );
        if !run.allowed.is_empty() {
            sb += &format!("\nQuest rewards it may still take from the gift chest: {}", run.allowed.len());
        }
    } else if run.t0_start == Some(false) {
        sb += "Not eligible for a game mode: created with upgrades enabled (its starting gear was not tier 0)";
    } else {
        sb += "Can start a game mode: created with the sniffer running and upgrades disabled, nothing against it yet";
        if run.pet {
            sb += "\nIt has a pet, so it cannot start a run without one";
        }
    }
    sb
}

/// Java `Upe.date`: `d MMM HH:mm` (English months: the locale the app runs in here).
fn date(zone: &crate::localtime::Zone, t: i64) -> String {
    let s = zone.local_date_time(t);
    let (y_m_d, hm) = s.split_once('T').unwrap_or((&s, ""));
    let mut p = y_m_d.split('-');
    let (_, m, d) =
        (p.next(), p.next().and_then(|m| m.parse::<usize>().ok()).unwrap_or(1), p.next().and_then(|d| d.parse::<u32>().ok()).unwrap_or(1));
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{d} {} {}", MONTHS[m - 1], &hm[..hm.len().min(5)])
}

fn span(zone: &crate::localtime::Zone, l: &Left) -> String {
    format!("between {} and {}", date(zone, l.from), date(zone, l.to))
}

/// The world around the rules.
pub struct Ctx<'a> {
    pub data: &'a GameData,
    pub zone: &'a crate::localtime::Zone,
    pub now: i64,
}

fn note(run: &mut Run, text: String) -> bool {
    if run.notes.contains(&text) {
        return false;
    }
    run.notes.push(text);
    if run.notes.len() > 20 {
        run.notes.remove(0);
    }
    true
}

fn break_run(run: &mut Run, why: String, now: i64) -> bool {
    if run.broken.is_some() {
        return false;
    }
    run.broken = Some(why);
    run.broken_at = now;
    true
}

impl Upe {
    /// Java `missionStep`: progress on a battle pass mission while playing this character. was_zero: the mission's
    /// progress was at 0 before this step (never started, or reset after a claim).
    pub fn mission_step(&mut self, mission: &str, char_id: i32, was_zero: bool, now: i64) {
        let standing = self.runs.get(&char_id).is_some_and(Run::standing);
        let known = self.missions.contains_key(mission);
        if was_zero || !known {
            self.missions
                .insert(mission.to_string(), MissionRun { char_id, from_zero: was_zero, clean: standing && was_zero, started_at: now });
            if !self.mission_keys.iter().any(|k| k == mission) {
                self.mission_keys.push(mission.to_string());
            }
            self.dirty = true;
        } else if let Some(m) = self.missions.get_mut(mission)
            && m.clean
            && (m.char_id != char_id || !standing)
        {
            m.clean = false; // partly solved by another character, or outside a standing run
            self.dirty = true;
        }
    }

    /// Java `missionClaimed`: a battle pass mission claimed while playing this character. Its rewards are clean if
    /// the mission began at 0 with this character and every step was its own, during its run: what turns up now is
    /// clean, and the items may be taken from the gift chest once each (`allowed`). Otherwise they count as a reward
    /// (not allowed). reward_groups: per group the item ids, one of which is given. Only items the run's mode allows
    /// in its loadout (e.g. UT or ST for a UPE) are added: the others stay out of its reach.
    pub fn mission_claimed(&mut self, data: &GameData, mission: Option<&str>, char_id: i32, reward_groups: &[Vec<i32>], now: i64) {
        let m = mission.and_then(|k| {
            self.mission_keys.retain(|x| x != k);
            self.missions.remove(k)
        });
        let standing = self.runs.get(&char_id).is_some_and(Run::standing);
        let clean = m.as_ref().is_some_and(|m| m.from_zero && m.clean && m.char_id == char_id) && standing;
        self.quest_origin = if clean { CRAFTED.into() } else { REWARD.into() }; // the same as a quest's reward from here on
        self.quest_at = now;
        self.last_quest = -1;
        if clean && let Some(run) = self.runs.get_mut(&char_id) {
            repair(run);
            let items = Items(data);
            for g in reward_groups {
                let fits: Vec<i32> =
                    g.iter().copied().filter(|id| Self::misfit(&items, &run.mode, *id, None, &run.palette).is_none()).collect();
                if fits.len() < g.len() {
                    crate::applog::line("upe", &format!("Mission reward items {:?} do not fit a {} loadout: left out", g, run.mode));
                }
                if !fits.is_empty() {
                    run.allowed.push(fits);
                }
            }
            self.soon = true;
        }
        let why = if clean {
            "clean (begun at 0 and solved by this character in its run)".to_string()
        } else {
            match &m {
                None => "not clean (its progress was not followed)".into(),
                Some(m) if !m.from_zero => "not clean (it had progress before)".into(),
                Some(m) if m.char_id != char_id => "not clean (begun by another character)".into(),
                Some(_) => "not clean (partly made elsewhere)".into(),
            }
        };
        crate::applog::line("upe", &format!("Mission {} claimed by character {char_id}: its reward is {why}", mission.unwrap_or("null")));
        self.dirty = true;
    }
}

/// Whether an item may be in the loadout of a run in this mode (UT or ST for a UPE, UT only for a pure UPE...).
pub fn fits_mode(data: &GameData, mode: &str, item: i32) -> bool {
    Upe::misfit(&Items(data), mode, item, None, &[]).is_none()
}

fn use_allowance(run: &mut Run, item: i32) -> bool {
    if let Some(i) = run.allowed.iter().position(|a| a.contains(&item)) {
        run.allowed.remove(i);
        return true;
    }
    false
}

/// Java `mergeRun`: what either PC saw of a run.
fn merge_run(mine: &mut Run, o: Run) {
    mine.fresh |= o.fresh;
    if o.t0_start == Some(false) || mine.t0_start.is_none() {
        mine.t0_start = o.t0_start;
    }
    mine.guild_locked |= o.guild_locked;
    // the trades of both, a verdict over "checking"
    for t in o.trades {
        match mine.trades.iter_mut().find(|x| x.at == t.at) {
            None => mine.trades.push(t),
            Some(m) => {
                if m.status == CHECKING && t.status != CHECKING {
                    m.status = t.status;
                    m.why = t.why;
                }
            }
        }
    }
    if o.marked_at > mine.marked_at {
        mine.mode = o.mode;
        mine.no_pet = o.no_pet;
        mine.palette = o.palette;
        mine.marked = o.marked;
        mine.marked_at = o.marked_at;
    }
    if o.broken.is_some() && (mine.broken.is_none() || o.broken_at < mine.broken_at) {
        mine.broken = o.broken;
        mine.broken_at = o.broken_at;
    }
    for n in o.notes {
        if !mine.notes.contains(&n) {
            mine.notes.push(n);
        }
    }
    // what either PC saw it gather
    for g in o.gathered {
        if !mine.gathered.iter().any(|x| x.item == g.item && x.at == g.at) {
            mine.gathered.push(g);
        }
    }
    mine.gathered.sort_by_key(|g| g.at);
    if o.last_seen > mine.last_seen {
        mine.last_seen = o.last_seen;
        mine.items = o.items;
        mine.enchants = o.enchants;
        mine.origin = o.origin;
        mine.since = o.since;
        mine.level = o.level;
        mine.base_stats = o.base_stats;
        mine.allowed = o.allowed;
        mine.pet = o.pet;
    }
}

impl Upe {
    /// Java `checking`: the gUPE trades still waiting for the partner's report (character, time, partner, me, got).
    pub fn checking(&self) -> Vec<Trade> {
        self.runs.values().flat_map(|r| r.trades.iter().filter(|t| t.status == CHECKING).cloned()).collect()
    }

    /// Java `tradeChecked`: the partner's report decided a gUPE trade: its items count as the guild's (ok) or as
    /// traded (the run breaks).
    pub fn trade_checked(&mut self, c: &Ctx, char_id: i32, at: i64, ok: bool, why: Option<String>, now: i64) {
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        repair(&mut run);
        let Some(t) = run.trades.iter_mut().find(|x| x.at == at && x.status == CHECKING) else {
            self.runs.insert(char_id, run);
            return;
        };
        t.status = if ok { "ok" } else { "illegal" }.into();
        t.why = why.clone();
        let partner = t.partner.clone();
        for i in 0..run.origin.len() {
            if run.origin[i] != CHECKING {
                continue;
            }
            run.origin[i] = if ok { GUILD } else { TRADE }.into();
            if ok {
                let (item, ench) = (run.items[i], run.enchants[i].clone());
                self.gathered(&mut run, item, ench, GUILD, now);
            }
        }
        if !ok {
            let who = if partner.trim().is_empty() { "another player".to_string() } else { partner };
            break_run(&mut run, format!("Traded with {who}: {}", why.unwrap_or_default()), now);
        }
        self.check(c, &mut run, now);
        self.runs.insert(char_id, run);
        self.dirty = true;
        self.soon = true;
    }
}

/// Java `repair`: lists that must line up.
fn repair(run: &mut Run) {
    let n = run.items.len();
    if run.origin.len() != n {
        run.origin = vec![UNKNOWN.into(); n];
    }
    if run.since.len() != n {
        run.since = vec![0; n];
    }
    if run.enchants.len() != n {
        run.enchants = vec![None; n];
    }
}

impl Upe {
    /// What the Java app kept (`upe.json`), read only, with Java's repair of each run. Unreadable: nothing.
    pub fn import(dir: &std::path::Path) -> Upe {
        let Ok(text) = std::fs::read_to_string(dir.join("upe.json")) else { return Upe::default() };
        Upe::parse(&text).unwrap_or_default()
    }

    /// Gson reading `State`, each run repaired.
    fn parse(text: &str) -> Result<Upe, crate::java::Thrown> {
        use crate::gson;
        use lg_world::json::Json;
        let read = || -> Result<Upe, crate::java::Thrown> {
            let mut u = Upe::default();
            let root = lg_world::json::parse(text).map_err(|_| crate::java::Thrown)?;
            if root == Json::Null {
                return Ok(u);
            }
            let root = gson::object(&root)?;
            u.runs_linked = true;
            if let Some(Json::Object(runs)) = root.get("runs") {
                for (k, v) in runs {
                    if *v == Json::Null {
                        continue;
                    }
                    let (mut run, missing) = read_run(v)?;
                    load_repair(&mut run, missing);
                    let id = crate::java::parse_int(k)?;
                    if !u.runs.contains_key(&id) {
                        u.run_keys.push(id);
                    }
                    u.runs.insert(id, run);
                }
            }
            if let Some(l) = gson::objects(root.get("left"), |l| {
                let l = gson::object(l)?;
                Ok(Left {
                    item: gson::int(l.get("item"))?.unwrap_or(0),
                    enchants: gson::ints(l.get("enchants"))?.flatten().unwrap_or_default(),
                    from: gson::long(l.get("from"))?.unwrap_or(0),
                    to: gson::long(l.get("to"))?.unwrap_or(0),
                    vault: gson::string(l.get("vault"))?.flatten().unwrap_or_default(),
                })
            })? {
                u.left = l;
            }
            if let Some(Json::Object(m)) = root.get("missions") {
                for (k, v) in m {
                    let v = gson::object(v)?;
                    if !u.missions.contains_key(k) {
                        u.mission_keys.push(k.clone());
                    }
                    u.missions.insert(
                        k.clone(),
                        MissionRun {
                            char_id: gson::int(v.get("charId"))?.unwrap_or(0),
                            from_zero: gson::boolean(v.get("fromZero"))?.unwrap_or(false),
                            clean: gson::boolean(v.get("clean"))?.unwrap_or(false),
                            started_at: gson::long(v.get("startedAt"))?.unwrap_or(0),
                        },
                    );
                }
            }
            Ok(u)
        };
        read()
    }

    /// Java `mergeSync`: another PC's runs taken in (each merged with ours), the vault items left unseen of both, and
    /// of each mission run the later start (the same start stays clean only if clean on both). True if anything
    /// changed; a document Gson cannot read changes nothing.
    pub fn merge_sync(&mut self, remote: &lg_world::json::Json) -> bool {
        let lg_world::json::Json::Object(_) = remote else { return false };
        let Ok(other) = Upe::parse(&remote.write()) else { return false };
        let mut changed = false;
        for k in &other.run_keys {
            let o = other.runs[k].clone();
            match self.runs.get_mut(&o.char_id) {
                None => {
                    if !self.run_keys.contains(&o.char_id) {
                        self.run_keys.push(o.char_id); // in the order put
                    }
                    self.runs.insert(o.char_id, o);
                    changed = true;
                }
                Some(mine) => {
                    let before = mine.clone();
                    merge_run(mine, o);
                    changed |= *mine != before;
                }
            }
        }
        for l in other.left {
            let same = |m: &Left| m.item == l.item && m.from == l.from && m.to == l.to && m.vault == l.vault && m.enchants == l.enchants;
            if !self.left.iter().any(same) {
                self.left.push(l);
                changed = true;
            }
        }
        for k in &other.mission_keys {
            let o = &other.missions[k];
            match self.missions.get_mut(k) {
                Some(mine) if o.started_at <= mine.started_at => {
                    if o.started_at == mine.started_at && mine.clean && !o.clean {
                        mine.clean = false;
                        changed = true;
                    }
                }
                _ => {
                    if !self.mission_keys.contains(k) {
                        self.mission_keys.push(k.clone());
                    }
                    self.missions.insert(k.clone(), o.clone());
                    changed = true;
                }
            }
        }
        self.dirty |= changed;
        changed
    }

    pub fn in_vault(&mut self, vault: bool) {
        self.in_vault_map = vault;
    }

    pub fn set_where(&mut self, map: &str) {
        self.r#where = map.to_string();
    }

    fn gathered(&self, run: &mut Run, item: i32, ench: Option<Vec<i32>>, origin: &str, now: i64) {
        if item < 1 || ![DROP, CRAFTED, GUILD].contains(&origin) || !(run.eligible() || run.marked) {
            return;
        }
        run.gathered.push(Gathered { item, enchants: ench, at: now, how: origin.into(), r#where: self.r#where.clone() });
    }

    fn starts_at_t0(items: &Items, run: &Run) -> Option<bool> {
        let mut any = false;
        for i in 0..run.items.len().min(3) {
            if run.items[i] < 1 || run.origin[i] != STARTER {
                continue;
            }
            let tier = items.tier(run.items[i]);
            if tier > 0 {
                return Some(false);
            }
            if tier == 0 {
                any = true;
            }
        }
        any.then_some(true)
    }

    /// Java `seen`: your character as the sniffer sees it (every few seconds).
    #[allow(clippy::too_many_arguments)]
    pub fn seen(
        &mut self,
        c: &Ctx,
        char_id: i32,
        level: i32,
        slots: &[i32],
        enchants: Option<&Vec<Vec<i32>>>,
        base_stats: Option<[i32; 8]>,
        first_sight: bool,
    ) {
        if char_id <= 0 {
            return;
        }
        let items = Items(c.data);
        let n = slots.len();
        let ench: Vec<Option<Vec<i32>>> = match enchants {
            Some(e) if e.len() == n => e.iter().cloned().map(Some).collect(),
            _ => vec![None; n],
        };
        let first = self.runs.get(&char_id).is_none_or(|r| r.last_seen == 0);
        if first {
            let marked = self.runs.get(&char_id).is_some_and(|r| r.marked);
            let mut run = Run::new(char_id);
            run.fresh = first_sight && level <= 1;
            run.marked = marked && run.fresh;
            run.items = slots.to_vec();
            run.enchants = ench;
            run.origin = vec![if run.fresh { STARTER } else { UNKNOWN }.to_string(); n];
            run.since = vec![0; n];
            run.last_seen = c.now;
            run.level = level;
            run.base_stats = base_stats;
            if run.fresh {
                run.t0_start = Self::starts_at_t0(&items, &run);
            }
            self.runs.insert(char_id, run);
            self.dirty = true;
        } else {
            let mut run = self.runs.remove(&char_id).expect("run");
            if self.update(c, &mut run, level, slots, ench, base_stats) {
                self.dirty = true;
            }
            self.runs.insert(char_id, run);
        }
    }

    fn update(
        &mut self,
        c: &Ctx,
        run: &mut Run,
        level: i32,
        slots: &[i32],
        ench: Vec<Option<Vec<i32>>>,
        base_stats: Option<[i32; 8]>,
    ) -> bool {
        let items = Items(c.data);
        let now = c.now;
        repair(run);
        if run.fresh
            && run.t0_start.is_none()
            && let Some(t0) = Self::starts_at_t0(&items, run)
        {
            run.t0_start = Some(t0);
            self.dirty = true;
        }
        let n = slots.len();
        let (old, old_origin, old_since) = (run.items.clone(), run.origin.clone(), run.since.clone());
        let gap = now - run.last_seen > 5 * 60_000;
        let mut origin: Vec<Option<String>> = vec![None; n];
        let mut since = vec![0i64; n];
        let mut taken = vec![false; old.len()];
        let mut changed = false;
        for i in 0..n {
            if i < old.len() && old[i] == slots[i] {
                origin[i] = Some(old_origin[i].clone());
                since[i] = old_since[i];
                taken[i] = true;
            }
        }
        for i in 0..n {
            if origin[i].is_some() {
                continue;
            }
            let item = slots[i];
            changed = true;
            if item < 1 {
                origin[i] = Some(UNKNOWN.into());
                continue;
            }
            if let Some(p) = self.take_pending(run.char_id, i as i32, item, now) {
                origin[i] = Some(p.origin.clone());
                if p.gain {
                    self.gathered(run, item, ench[i].clone(), &p.origin, now);
                }
                continue;
            }
            let from = (0..old.len()).find(|&j| !taken[j] && old[j] == item && (j >= n || slots[j] != item));
            if let Some(j) = from {
                taken[j] = true;
                origin[i] = Some(old_origin[j].clone());
                since[i] = old_since[j];
                continue;
            }
            let o = if !gap && now - self.forged_at < CONTEXT_MS {
                self.forged_origin.clone()
            } else if !gap && now - self.quest_at < CONTEXT_MS {
                self.quest_parts.remove(&self.last_quest);
                if self.quest_origin == CRAFTED {
                    use_allowance(run, item);
                }
                self.quest_origin.clone()
            } else if !gap && now - self.reward_at < CONTEXT_MS {
                REWARD.into()
            } else if !gap && now - self.traded_at < CONTEXT_MS {
                if guild(&run.mode) && run.standing() { CHECKING.into() } else { TRADE.into() }
            } else if !gap && self.in_vault_map {
                if use_allowance(run, item) { CRAFTED.into() } else { VAULT.into() }
            } else {
                since[i] = if gap { run.last_seen } else { now };
                UNKNOWN.into()
            };
            origin[i] = Some(o.clone());
            self.gathered(run, item, ench[i].clone(), &o, now);
        }
        run.items = slots.to_vec();
        run.enchants = ench;
        run.origin = origin.into_iter().map(|o| o.unwrap_or(UNKNOWN.into())).collect();
        run.since = since;
        if gap {
            changed |= self.potions_while_away(c, run, level, base_stats, now);
        }
        run.last_seen = now;
        run.level = level;
        if base_stats.is_some() {
            run.base_stats = base_stats;
        }
        changed |= self.check(c, run, now);
        changed
    }

    fn potions_while_away(&self, c: &Ctx, run: &mut Run, level: i32, base: Option<[i32; 8]>, now: i64) -> bool {
        let (Some(base), Some(before)) = (base, run.base_stats) else { return false };
        if !run.standing() || level != run.level || level < 20 {
            return false;
        }
        let items = Items(c.data);
        let mut changed = false;
        for stat in 0..8 {
            if base[stat] <= before[stat] {
                continue;
            }
            if let Some(l) = self.left.iter().find(|l| items.potion_stat(l.item) == stat as i32 && l.to >= run.last_seen && l.from <= now) {
                let text = format!(
                    "{} left the {} ({}) while this character's stats went up unseen",
                    items.name(l.item),
                    vault_name(&l.vault),
                    span(c.zone, l)
                );
                changed |= note(run, text);
            }
        }
        changed
    }

    fn take_pending(&mut self, char_id: i32, slot: i32, item: i32, now: i64) -> Option<Pending> {
        self.pending.retain(|p| now - p.at <= CONTEXT_MS);
        let i = self.pending.iter().position(|p| p.char_id == char_id && p.slot == slot && p.item == item)?;
        Some(self.pending.remove(i))
    }

    fn announce(&mut self, run: &mut Run, slot: i32, item: i32, origin: &str, now: i64, gain: bool) -> bool {
        if origin == UNKNOWN {
            return false;
        }
        if let Ok(s) = usize::try_from(slot)
            && run.items.get(s) == Some(&item)
        {
            if run.origin[s] == origin {
                return false;
            }
            let was_own = run.origin[s] == DROP || run.origin[s] == CRAFTED;
            run.origin[s] = origin.into();
            run.since[s] = 0;
            if !was_own && gain {
                let e = run.enchants[s].clone();
                self.gathered(run, item, e, origin, now);
            }
            return true;
        }
        self.pending.retain(|p| now - p.at <= CONTEXT_MS);
        self.pending.push(Pending { char_id: run.char_id, slot, item, origin: origin.into(), at: now, gain });
        false
    }

    fn from_vault(run: &mut Run, section: Option<&str>, item: i32) -> String {
        let Some(sec) = section else { return UNKNOWN.into() };
        if sec == crate::holdings::GIFT_CHEST && use_allowance(run, item) {
            return CRAFTED.into();
        }
        VAULT.into()
    }

    /// Java `moved`: a move the game confirmed: the slot of yours that got an item learns where it came from.
    #[allow(clippy::too_many_arguments)]
    pub fn moved(
        &mut self,
        c: &Ctx,
        char_id: i32,
        player_id: i32,
        from: (i32, i32, i32),
        to: (i32, i32, i32),
        from_section: Option<&str>,
        from_bag: bool,
        to_section: Option<&str>,
        to_bag: bool,
    ) {
        if char_id <= 0 {
            return;
        }
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        let now = c.now;
        let mut changed = false;
        if from.0 == player_id && from.2 > 0 {
            let o = if to.0 == player_id {
                run.origin_at(to.1)
            } else if to_bag {
                DROP.into()
            } else {
                Self::from_vault(&mut run, to_section, from.2)
            };
            changed |= self.announce(&mut run, from.1, from.2, &o, now, to.0 != player_id);
        }
        if to.0 == player_id && to.2 > 0 {
            let o = if from.0 == player_id {
                run.origin_at(from.1)
            } else if from_bag {
                DROP.into()
            } else {
                Self::from_vault(&mut run, from_section, to.2)
            };
            changed |= self.announce(&mut run, to.1, to.2, &o, now, from.0 != player_id);
        }
        if changed {
            self.check(c, &mut run, now);
            self.dirty = true;
        }
        self.runs.insert(char_id, run);
    }

    /// Java `used`: an item used from a slot of yours (or straight from a vault container): stat potions and loot
    /// boosts are checked.
    pub fn used(&mut self, c: &Ctx, char_id: i32, slot: i32, item: i32, section: Option<&str>) {
        let items = Items(c.data);
        let potion = items.potion_stat(item) >= 0;
        let boost = items.loot_boost(item);
        if char_id <= 0 || !potion && !boost {
            return;
        }
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        let now = c.now;
        let mut changed = false;
        if run.standing() {
            let (name, verb) = (items.name(item), if potion { "Drank a " } else { "Used a " });
            if let Some(sec) = section {
                changed = break_run(&mut run, format!("{verb}{name} from the {}", sec.to_lowercase()), now);
            } else {
                let o = run.origin_at(slot);
                changed = match o.as_str() {
                    VAULT => break_run(&mut run, format!("{verb}{name} taken from the vault"), now),
                    TRADE => break_run(&mut run, format!("{verb}{name} got in a trade"), now),
                    REWARD => break_run(&mut run, format!("{verb}{name}, bought or given as a reward"), now),
                    FORGED_TAINTED => break_run(&mut run, format!("{verb}{name} made from things of the vault or a trade"), now),
                    GUILD | CHECKING => {
                        if !guild(&run.mode) {
                            break_run(&mut run, format!("{verb}{name} traded from a guild mate (only a guild mode may)"), now)
                        } else if !run.guild_locked {
                            run.guild_locked = true;
                            true
                        } else {
                            false
                        }
                    }
                    UNKNOWN => match usize::try_from(slot).ok().filter(|&s| s < run.items.len()) {
                        Some(s) => match self.left_vault(item, run.enchants[s].as_ref(), run.since[s], now) {
                            Some(l) => {
                                let why = format!(
                                    "{verb}{name} that left the {} while the sniffer was off ({})",
                                    vault_name(&l.vault),
                                    span(c.zone, &l)
                                );
                                break_run(&mut run, why, now)
                            }
                            None => false,
                        },
                        None => false,
                    },
                    _ => false,
                };
            }
        }
        if changed {
            self.dirty = true;
        }
        self.runs.insert(char_id, run);
    }

    /// Java `tradeStart`: a trade window opened.
    pub fn trade_start(
        &mut self,
        partner: &str,
        mine: Vec<i32>,
        mine_ench: Vec<Option<Vec<i32>>>,
        theirs: Vec<i32>,
        theirs_ench: Vec<Option<Vec<i32>>>,
    ) {
        self.trade_partner = partner.to_string();
        self.my_offer = vec![false; mine.len()];
        self.their_offer = vec![false; theirs.len()];
        self.my_trade = mine;
        self.their_trade = theirs;
        self.my_trade_ench = mine_ench;
        self.their_trade_ench = theirs_ench;
    }

    /// The items the partner put in the trade (what you got, once it went through).
    /// The player traded with last (empty when not known).
    pub fn trade_partner(&self) -> &str {
        &self.trade_partner
    }

    pub fn their_offered(&self) -> Vec<i32> {
        self.their_trade
            .iter()
            .enumerate()
            .filter(|(i, it)| **it > 0 && self.their_offer.get(*i).copied().unwrap_or(false))
            .map(|(_, it)| *it)
            .collect()
    }

    /// Java `tradeOffers`.
    pub fn trade_offers(&mut self, mine: &[bool], theirs: &[bool]) {
        self.my_offer = mine.to_vec();
        self.their_offer = theirs.to_vec();
    }

    /// Java `traded`: a trade went through. Only a guild mode may trade.
    pub fn traded(&mut self, c: &Ctx, char_id: i32, me: Option<&str>) {
        self.traded_at = c.now;
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        if run.standing() {
            repair(&mut run);
            let partner = if self.trade_partner.trim().is_empty() { "another player".to_string() } else { self.trade_partner.clone() };
            if !guild(&run.mode) {
                break_run(&mut run, format!("Traded with {partner}"), self.traded_at);
            } else {
                let item = |i: i32, e: Option<Vec<i32>>, clean: bool| TradeItem { item: i, enchants: e, clean };
                let mut t = Trade {
                    at: self.traded_at,
                    char_id,
                    me: me.unwrap_or("").to_string(),
                    partner: self.trade_partner.clone(),
                    mode: run.mode.clone(),
                    standing: true,
                    gave: Vec::new(),
                    got: Vec::new(),
                    status: CHECKING.into(),
                    why: None,
                };
                for (i, &it) in self.my_trade.iter().enumerate() {
                    if !self.my_offer.get(i).copied().unwrap_or(false) || it < 1 {
                        continue;
                    }
                    t.gave.push(item(it, self.my_trade_ench.get(i).cloned().flatten(), own_for_trade(&run.origin_at(i as i32))));
                }
                for (i, &it) in self.their_trade.iter().enumerate() {
                    if !self.their_offer.get(i).copied().unwrap_or(false) || it < 1 {
                        continue;
                    }
                    t.got.push(item(it, self.their_trade_ench.get(i).cloned().flatten(), false));
                }
                if t.got.is_empty() {
                    t.status = "ok".into();
                }
                run.trades.push(t);
                self.soon = true; // the partner checks this report
                let cut = self.traded_at - KEEP_TRADES_MS;
                run.trades.retain(|x| x.at >= cut);
            }
            self.dirty = true;
        }
        self.runs.insert(char_id, run);
    }

    /// Java `rewarded`: the game gave or sold you something.
    pub fn rewarded(&mut self, now: i64) {
        self.reward_at = now;
    }

    /// Java `questHandIn`.
    pub fn quest_hand_in(&mut self, char_id: i32, quest_id: i32, slots: &[i32], rewards: Option<&[i32]>, reward_of_choice: bool) {
        let run = self.runs.get(&char_id);
        let mut clean = run.is_some_and(Run::standing);
        if let Some(r) = run {
            for s in slots {
                if tainted_in(&r.origin_at(*s), &r.mode) {
                    clean = false;
                }
            }
        }
        self.last_quest = quest_id;
        self.last_quest_part = Some((char_id, clean));
        self.last_rewards = rewards.map(<[i32]>::to_vec).unwrap_or_default();
        self.last_choice = reward_of_choice;
    }

    /// Java `questAnswer`.
    pub fn quest_answer(&mut self, ok: bool, now: i64) {
        let Some(part) = self.last_quest_part.filter(|_| ok) else { return };
        let parts = self.quest_parts.entry(self.last_quest).or_default();
        parts.push(part);
        let char_id = part.0;
        let clean = parts.iter().all(|p| p.0 == char_id && p.1);
        self.quest_origin = if clean { CRAFTED } else { REWARD }.into();
        self.quest_at = now;
        self.last_quest_part = None;
        if clean
            && !self.last_rewards.is_empty()
            && let Some(run) = self.runs.get_mut(&char_id)
        {
            repair(run);
            if self.last_choice {
                run.allowed.push(self.last_rewards.clone());
            } else {
                for &r in &self.last_rewards {
                    if r > 0 {
                        run.allowed.push(vec![r]);
                    }
                }
            }
            self.dirty = true;
        }
    }

    /// Java `forgeRequest`.
    pub fn forge_request(&mut self, char_id: i32, slots: &[i32]) {
        let run = self.runs.get(&char_id);
        self.forge_inputs = slots.iter().map(|s| run.map_or(UNKNOWN.into(), |r| r.origin_at(*s))).collect();
        self.forge_mode = run.map_or(UPE.into(), |r| r.mode.clone());
    }

    /// Java `forgeResult`.
    pub fn forge_result(&mut self, c: &Ctx, char_id: i32, success: bool, results: Option<(&[i32], &[i32])>) {
        if !success {
            return;
        }
        let now = c.now;
        let clean = !self.forge_inputs.iter().any(|o| tainted_in(o, &self.forge_mode));
        self.forged_origin = if clean { CRAFTED } else { FORGED_TAINTED }.into();
        self.forged_at = now;
        self.forge_inputs.clear();
        let Some((slots, items)) = results else { return };
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        let mut changed = false;
        let o = self.forged_origin.clone();
        for i in 0..slots.len().min(items.len()) {
            if items[i] > 0 {
                changed |= self.announce(&mut run, slots[i], items[i], &o, now, true);
            }
        }
        if changed {
            self.check(c, &mut run, now);
            self.dirty = true;
        }
        self.runs.insert(char_id, run);
    }

    /// Java `vaultChanged`: a vault looked at again: what is gone left it in between.
    pub fn vault_changed(
        &mut self,
        c: &Ctx,
        vault: &str,
        before_at: i64,
        before: &[(i32, Option<Vec<i32>>)],
        now_at: i64,
        now: &[(i32, Option<Vec<i32>>)],
    ) {
        if before_at <= 0 {
            return;
        }
        let mut remaining: HashMap<String, i32> = HashMap::new();
        for (item, e) in now {
            if *item > 0 {
                *remaining.entry(key(*item, e.as_deref().unwrap_or(&[]))).or_insert(0) += 1;
            }
        }
        let mut changed = false;
        for (item, e) in before {
            if *item < 1 {
                continue;
            }
            let ench = e.clone().unwrap_or_default();
            let k = key(*item, &ench);
            let left = remaining.get(&k).copied().unwrap_or(0);
            if left > 0 {
                remaining.insert(k, left - 1);
                continue;
            }
            self.left.push(Left { item: *item, enchants: ench, from: before_at, to: now_at, vault: vault.into() });
            changed = true;
        }
        let cut = c.now - KEEP_LEFT_MS;
        self.left.retain(|l| l.to >= cut);
        if changed {
            let ids: Vec<i32> = self.runs.keys().copied().collect();
            for id in ids {
                let mut run = self.runs.remove(&id).expect("run");
                self.check(c, &mut run, c.now);
                self.runs.insert(id, run);
            }
            self.dirty = true;
        }
    }

    fn left_vault(&self, item: i32, ench: Option<&Vec<i32>>, since: i64, until: i64) -> Option<Left> {
        if since <= 0 {
            return None;
        }
        self.left
            .iter()
            .find(|l| {
                l.item == item
                    && l.to >= since
                    && l.from <= until
                    && ench.is_some_and(|e| !e.is_empty() && sorted(Some(e)) == sorted(Some(&l.enchants)))
            })
            .cloned()
    }

    fn left_vault_any(&self, item: i32, since: i64, until: i64) -> Option<Left> {
        if since <= 0 {
            return None;
        }
        self.left.iter().find(|l| l.item == item && l.to >= since && l.from <= until).cloned()
    }

    /// Java `misfit`: why this item may not be in the loadout of a run in this mode.
    /// `palette`: a C-UPE run's items in a colour of your own, as kept when it started (empty: as the colour has them now).
    fn misfit(items: &Items, mode: &str, item: i32, ench: Option<&Vec<i32>>, palette: &[i32]) -> Option<&'static str> {
        let b = base(mode);
        if b == PPE {
            return None;
        }
        if b == DIVINE_PE {
            return if ench.is_none_or(|e| e.len() < 4) { Some("not a divine item (four enchantment slots)") } else { None };
        }
        if !items.untiered(item) {
            return Some("a tiered item");
        }
        if b == STPE && !items.st(item) {
            return Some("not a set item (ST)");
        }
        if b == PUPE && items.st(item) {
            return Some("a set item (ST): a pure UPE takes UT only");
        }
        if b == SHINY_UPE && !items.shiny(item) {
            return Some("not a shiny item");
        }
        if kind(mode) == CUPE {
            if items.st(item) {
                return Some("a set item (ST): a C-UPE takes UT items only");
            }
            // an item whose colour cannot be told keeps the benefit of the doubt
            if let (Some(want), Some(is)) = (colour(mode), items.0.ut_colours.get(&item))
                && !want.fits(is)
            {
                return Some("not of the run's colours");
            }
            if let Some(o) = own(mode) {
                let fits = if palette.is_empty() {
                    !items.0.ut_colours.contains_key(&item) || lg_gamedata::colours::own_fits(items.0, item, &o)
                } else {
                    palette.contains(&item)
                };
                if !fits {
                    return Some("not among the items of the run's colour");
                }
            }
        }
        None
    }

    /// Java `pets`: whether each listed character has a pet (from the character list), for the no-pet rule; in
    /// Java's `HashMap` order of the characters.
    pub fn pets(&mut self, c: &Ctx, pets: &[(i32, bool)], now: i64) {
        if pets.is_empty() {
            return;
        }
        let mut changed = false;
        for id in lg_world::fight::java_hash_order(&pets.iter().map(|p| p.0).collect::<Vec<_>>()) {
            let has = pets.iter().find(|p| p.0 == id).expect("listed").1;
            let Some(mut run) = self.runs.remove(&id) else { continue };
            if run.pet != has {
                run.pet = has;
                changed = true;
                self.check(c, &mut run, now);
            }
            self.runs.insert(id, run);
        }
        if changed {
            self.dirty = true;
        }
    }

    /// Java `check`: the loadout of a standing run.
    fn check(&self, c: &Ctx, run: &mut Run, now: i64) -> bool {
        if !run.standing() {
            return false;
        }
        let items = Items(c.data);
        let mut changed = false;
        if run.marked && run.broken.is_none() {
            if run.t0_start == Some(false) {
                changed |= break_run(run, "Created with upgrades enabled (its starting gear was not tier 0)".into(), now);
            } else if run.no_pet && run.pet {
                changed |= break_run(run, "Played with a pet".into(), now);
            }
        }
        let mut i = 0;
        while i < LOADOUT.min(run.items.len()) && run.broken.is_none() {
            let item = run.items[i];
            if item < 1 || run.origin[i] == STARTER {
                i += 1;
                continue;
            }
            let (o, name) = (run.origin[i].clone(), items.name(item));
            if let Some(m) = Self::misfit(&items, &run.mode, item, run.enchants[i].as_ref(), &run.palette) {
                changed |= break_run(run, format!("Equipped {name}, {m}"), now);
            } else if o == GUILD || o == CHECKING {
                if !guild(&run.mode) {
                    changed |= break_run(run, format!("Equipped {name} traded from a guild mate (only a guild mode may)"), now);
                } else if !run.guild_locked {
                    run.guild_locked = true;
                    changed = true;
                }
            } else if o == VAULT {
                changed |= break_run(run, format!("Equipped {name} taken from the vault"), now);
            } else if o == TRADE {
                changed |= break_run(run, format!("Equipped {name} got in a trade"), now);
            } else if o == REWARD {
                changed |= break_run(run, format!("Equipped {name}, bought or given as a reward (not a drop)"), now);
            } else if o == FORGED_TAINTED {
                changed |= break_run(run, format!("Equipped {name}, forged from things of the vault or a trade"), now);
            } else if o == UNKNOWN {
                if let Some(l) = self.left_vault(item, run.enchants[i].as_ref(), run.since[i], run.last_seen) {
                    let why = format!(
                        "Equipped {name}: the same item, enchantments and all, left the {} while the sniffer was off ({})",
                        vault_name(&l.vault),
                        span(c.zone, &l)
                    );
                    changed |= break_run(run, why, now);
                } else if let Some(any) = self.left_vault_any(item, run.since[i], run.last_seen) {
                    let text = format!(
                        "{name} is equipped, and a copy left the {} in the same time ({}); it may be its own drop",
                        vault_name(&any.vault),
                        span(c.zone, &any)
                    );
                    changed |= note(run, text);
                }
            }
            i += 1;
        }
        changed
    }

    /// Java `mark`: starts a run in this mode (None: keep the run's), or takes the mark off.
    pub fn mark(&mut self, c: &Ctx, char_id: i32, on: bool, mode: Option<&str>, no_pet: Option<bool>) {
        let Some(mut run) = self.runs.remove(&char_id) else { return };
        repair(&mut run);
        let ok = if on {
            let m = mode.filter(|m| known(m)).map_or(run.mode.clone(), str::to_string);
            let np = no_pet.unwrap_or(run.no_pet);
            if run.can_start(&m, np) {
                // a colour of your own: the items that fit it now are the run's
                run.palette = own(&m).map_or_else(Vec::new, |o| lg_gamedata::colours::own_items(c.data, &o));
                run.mode = m;
                run.no_pet = np;
                run.marked = true;
                true
            } else {
                false
            }
        } else if run.marked {
            run.marked = false;
            true
        } else {
            false
        };
        if ok {
            run.marked_at = c.now;
            self.check(c, &mut run, c.now);
            self.dirty = true;
        }
        self.runs.insert(char_id, run);
    }

    /// Java `setMode`: a run not started yet may take any mode it can start; a started one only turns its guild
    /// version on or off (off only while it never equipped or used a guild mate's item). Whether it switched.
    pub fn set_mode(&mut self, c: &Ctx, char_id: i32, mode: &str) -> bool {
        if !known(mode) {
            return false;
        }
        let Some(mut run) = self.runs.remove(&char_id) else { return false };
        let ok = (|| {
            if !(run.standing() || run.potential()) {
                return false;
            }
            repair(&mut run);
            if mode == run.mode {
                return true;
            }
            if run.marked {
                if base(mode) != base(&run.mode) || (!guild(mode) && run.guild_locked) {
                    return false;
                }
            } else if !run.can_start(mode, run.no_pet) {
                return false;
            }
            run.mode = mode.to_string();
            self.check(c, &mut run, c.now);
            self.dirty = true;
            true
        })();
        self.runs.insert(char_id, run);
        ok
    }

    /// Java `setNoPet`: on only before the run starts and while no pet follows it; off any time. Whether it changed.
    pub fn set_no_pet(&mut self, char_id: i32, no_pet: bool) -> bool {
        let Some(run) = self.runs.get_mut(&char_id) else { return false };
        if run.no_pet == no_pet || (no_pet && (run.marked || !run.potential() || run.pet)) {
            return false;
        }
        run.no_pet = no_pet;
        self.dirty = true;
        true
    }

    /// For the comparison with Java.
    pub fn dump(&self) -> String {
        let q = |s: &str| lg_protocol::dump::to_string(&s.to_string());
        let ints = |v: &[i32]| format!("[{}]", v.iter().map(i32::to_string).collect::<Vec<_>>().join(","));
        let oints = |v: &Option<Vec<i32>>| v.as_ref().map_or("null".into(), |v| ints(v));
        let mut out = format!(
            "upe forged={}/{} traded={} reward={} quest={}/{} vaultmap={} where={} pending={} left={} missions={}\n",
            self.forged_at,
            self.forged_origin,
            self.traded_at,
            self.reward_at,
            self.quest_at,
            self.quest_origin,
            self.in_vault_map,
            q(&self.r#where),
            self.pending.len(),
            self.left.len(),
            self.missions.len()
        );
        let mut ids: Vec<&i32> = self.runs.keys().collect();
        ids.sort();
        for id in ids {
            let r = &self.runs[id];
            let gathered: Vec<String> =
                r.gathered.iter().map(|g| format!("{}/{}/{}/{}/{}", g.item, oints(&g.enchants), g.at, g.how, q(&g.r#where))).collect();
            let trades: Vec<String> =
                r.trades.iter().map(|t| format!("{}/{}/{}/{}/{}", t.at, q(&t.partner), t.gave.len(), t.got.len(), t.status)).collect();
            out.push_str(&format!(
                "run {} mode={} fresh={} marked={}@{} broken={}@{} notes={} seen={} items={} ench=[{}] origin=[{}] since={:?} lvl={} base={} allowed={} gathered=[{}] locked={} trades=[{}] t0={} pet={} nopet={}\n",
                r.char_id,
                r.mode,
                r.fresh,
                r.marked,
                r.marked_at,
                r.broken.as_deref().map_or("null".into(), q),
                r.broken_at,
                r.notes.iter().map(|n| q(n)).collect::<Vec<_>>().join("|"),
                r.last_seen,
                ints(&r.items),
                r.enchants.iter().map(oints).collect::<Vec<_>>().join(","),
                r.origin.join(","),
                r.since,
                r.level,
                r.base_stats.map_or("null".into(), |b| ints(&b)),
                r.allowed.iter().map(|a| ints(a)).collect::<Vec<_>>().join(";"),
                gathered.join(","),
                r.guild_locked,
                trades.join(","),
                r.t0_start.map_or("null".into(), |b| b.to_string()),
                r.pet,
                r.no_pet
            ).replace(" ", " "));
        }
        out
    }
}

#[cfg(test)]
mod mission_tests {
    use super::*;

    /// A standing run in a mode; PPE takes any item, so the rewards' items need no game data.
    fn with_run(char_id: i32, mode: &str) -> Upe {
        let mut u = Upe::default();
        let mut r = Run::new(char_id);
        r.marked = true;
        r.mode = mode.into();
        u.runs.insert(char_id, r);
        u
    }

    #[test]
    fn a_reward_outside_the_modes_loadout_is_left_out() {
        let data = GameData::default(); // item 23624 not known: not UT or ST
        let mut u = with_run(7, "UPE");
        u.mission_step("57:1001", 7, true, 1);
        u.mission_claimed(&data, Some("57:1001"), 7, &[vec![23624]], 2);
        assert!(u.runs[&7].allowed.is_empty());
    }

    #[test]
    fn a_mission_solved_alone_from_zero_allows_its_reward() {
        let mut u = with_run(7, PPE);
        u.mission_step("57:1001", 7, true, 1);
        u.mission_step("57:1001", 7, false, 2);
        u.mission_claimed(&GameData::default(), Some("57:1001"), 7, &[vec![23624]], 3);
        assert_eq!(u.runs[&7].allowed, vec![vec![23624]]);
        assert!(u.missions.is_empty() && u.mission_keys.is_empty());
    }

    #[test]
    fn a_step_by_another_character_or_earlier_progress_spoils_it() {
        let mut u = with_run(7, PPE);
        u.mission_step("57:1001", 7, true, 1);
        u.mission_step("57:1001", 8, false, 2); // another character helped
        u.mission_claimed(&GameData::default(), Some("57:1001"), 7, &[vec![23624]], 3);
        assert!(u.runs[&7].allowed.is_empty());

        let mut u = with_run(7, PPE);
        u.mission_step("57:1002", 7, false, 1); // it had progress before
        u.mission_claimed(&GameData::default(), Some("57:1002"), 7, &[vec![23624]], 2);
        assert!(u.runs[&7].allowed.is_empty());
    }
}

#[cfg(test)]
mod label_tests {
    #[test]
    fn modes_are_named_with_the_guild_mark_at_the_upe_or_pe() {
        let names: Vec<String> = super::MODES.iter().map(|m| super::label(m)).collect();
        assert_eq!(names, ["PPE", "gPPE", "UPE", "gUPE", "P-UPE", "P-gUPE", "ST-PE", "ST-gPE", "S-UPE", "S-gUPE", "D-PE", "D-gPE"]);
    }

    #[test]
    fn a_c_upe_keeps_its_colour() {
        use lg_gamedata::colours::GROUPS;
        let m = super::with_colour(false, &GROUPS[0]);
        assert_eq!(m, "CUPE:RedOrangeYellow");
        assert!(super::known(&m) && super::known("gCUPE:PurplePink"));
        assert!(!super::known("CUPE") && !super::known("CUPE:Mauve"), "a C-UPE needs a colour it knows");
        assert_eq!((super::label(&m), super::named(&m)), ("C-UPE".to_string(), "C-UPE · Red, Orange, Yellow".to_string()));
        assert_eq!(super::named("gCUPE:Rainbow"), "C-gUPE · Rainbow");
        assert_eq!(super::named("CUPE:Pink"), "C-UPE · Pink", "a colour alone");
        assert_eq!(super::with_guild(&m, true), "gCUPE:RedOrangeYellow", "the guild version keeps the colour");
        assert_eq!((super::category(&m), super::info(&m).code), ("UPE", "CUPE"));
        assert_eq!(super::colour("UPE"), None);
    }

    #[test]
    fn a_c_upe_loadout_holds_only_its_colour() {
        use lg_gamedata::colours::Colour;
        use lg_gamedata::items::Item;
        let mut d = lg_gamedata::GameData::default();
        let item = |id: i32, label: &str| {
            let mut it = Item::new(id);
            it.slot_type = 9;
            it.labels.insert(label.to_string());
            it
        };
        for it in [item(1, "UT"), item(2, "UT"), item(3, "ST"), item(4, "UT"), item(5, "T7_RING")] {
            d.items.insert(it);
        }
        d.ut_colours.insert(1, vec![Colour::Orange, Colour::Yellow]);
        d.ut_colours.insert(2, vec![Colour::Blue]);
        d.ut_colours.insert(6, vec![Colour::Red, Colour::Orange, Colour::Purple]);
        d.ut_colours.insert(7, vec![Colour::Orange, Colour::Cyan, Colour::Green]);
        d.ut_colours.insert(8, vec![Colour::Red, Colour::Blue, Colour::Green]);
        d.ut_colours.insert(9, vec![Colour::Red]);
        for id in [6, 7, 8, 9] {
            d.items.insert(item(id, "UT"));
        }
        let items = super::Items(&d);
        let fit = |mode: &str, id: i32| super::Upe::misfit(&items, mode, id, None, &[]);
        let misfit = |id: i32| fit("CUPE:RedOrangeYellow", id);
        assert_eq!(misfit(1), None, "orange and yellow: any of red, orange, yellow");
        assert_eq!(misfit(9), None, "red alone too");
        assert!(misfit(2).is_some_and(|w| w.contains("colour")), "a blue one");
        assert!(misfit(3).is_some_and(|w| w.contains("ST")), "a set ring");
        assert_eq!(misfit(4), None, "a colour not told: the benefit of the doubt");
        assert!(misfit(5).is_some_and(|w| w.contains("tiered")), "a tiered ring");
        assert_eq!((fit("CUPE:RedOrangePink", 9), fit("CUPE:Red", 9)), (None, None), "red: red, orange, pink and red alone");
        assert!(fit("CUPE:Orange", 9).is_some(), "but not orange alone");
        assert_eq!(fit("gCUPE:BlueGreen", 7), None, "cyan and green: the guild version the same");
        assert!(fit("CUPE:BlueGreen", 2).is_some(), "blue without green");
        assert!(fit("CUPE:BluePurple", 2).is_some(), "blue alone is one of blue, cyan, purple");
        assert_eq!(fit("CUPE:Blue", 2), None, "but it is blue");
        assert_eq!(misfit(6), None, "red and orange");
        assert!(fit("CUPE:PurplePink", 6).is_some(), "purple without pink");
        assert_eq!(fit("CUPE:Rainbow", 7), None, "orange (for red and yellow), cyan and green: a rainbow");
        assert!(fit("CUPE:Rainbow", 8).is_some(), "no yellow or orange: not a rainbow");
        // a colour of your own: near the hue (measured, or the colour's usual place), black and white at the ends; a
        // run keeps the items it started with
        let o = super::own("gCUPE:Own:228:20:50:25").unwrap();
        assert_eq!((o.hue, o.within, o.r, o.shade), (228.0, 20.0, 0.5, 0.25));
        assert_eq!(super::with_own(true, &o), "gCUPE:Own:228:20:50:25");
        assert!(super::known("CUPE:Own:-1:0") && !super::known("CUPE:Own:x:1"), "an older one too");
        assert_eq!(fit("CUPE:Own:230:10:45:20", 2), None, "blue near 230, pure");
        assert!(fit("CUPE:Own:230:10:95:4", 2).is_some(), "not near black");
        assert!(fit("CUPE:Own:120:10:45:20", 2).is_some(), "not near green");
        assert_eq!(super::Upe::misfit(&items, "CUPE:Own:120:10:45:20", 2, None, &[2]), None, "kept when the run started");
        assert!(super::Upe::misfit(&items, "CUPE:Own:230:10:45:20", 2, None, &[9]).is_some(), "not kept: out");
    }
}
