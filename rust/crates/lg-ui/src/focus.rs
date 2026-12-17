//! The focus: one game mode run, or one character you added with its eye under Characters, the whole app is about
//! while it is on. The other tabs then show what is relative to its character: its side of the forge resources, its
//! own finds, and for a run the missions it can still do. A focus can also be a period (picked on the Playbag's
//! difficulty chart): Battles > Dungeons then shows only the dungeons of that time; or a player (picked on the
//! Playbag's sankey): only the dungeons you ran with them.

use lg_app::App;
use lg_app::characters::Char;
use lg_app::properties::Properties;
use lg_app::upe::Run;

/// The setting holding the focus: "run:<char id>", "char:<char id>", "period:<from>-<to>" or "mate:<name>", empty
/// for none.
pub const KEY: &str = "focus";
/// The characters added to the focus row with their eye (Characters tab): char ids, comma-separated.
pub const CHARS_KEY: &str = "focusChars";

/// The characters added with their eye, in the order added.
pub fn chars(props: &Properties) -> Vec<i32> {
    props.get(CHARS_KEY).unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).collect()
}

/// The setting for that list.
pub fn chars_value(ids: &[i32]) -> String {
    ids.iter().map(i32::to_string).collect::<Vec<_>>().join(",")
}

/// The characters added with their eye that can be the focus: alive, and not one of the runs already in the row.
pub fn char_candidates<'a>(app: &'a App, props: &Properties) -> Vec<&'a Char> {
    let runs: Vec<i32> = candidates(app).iter().map(|(r, _)| r.char_id).collect();
    chars(props).into_iter().filter(|id| !runs.contains(id)).filter_map(|id| app.characters.get(id).filter(|c| c.alive)).collect()
}

/// The character the focus is on, a run's or one added with its eye, while it can still be the focus.
pub fn focused_char<'a>(app: &'a App, props: &Properties) -> Option<&'a Char> {
    let v = props.get(KEY)?;
    if let Some(id) = v.strip_prefix("char:").and_then(|i| i.parse::<i32>().ok()) {
        // any living character (one with a run too: its eye sets it as a character)
        return app.characters.get(id).filter(|c| c.alive);
    }
    current(app, props).map(|(_, c)| c)
}

/// The character in focus, a dead one too: for the views picking a character (or its class) to follow the focus.
pub fn focused_char_any<'a>(app: &'a App, props: &Properties) -> Option<&'a Char> {
    focused_char(app, props).or_else(|| {
        let id = props.get(KEY)?.strip_prefix("char:")?.parse::<i32>().ok()?;
        app.characters.get(id)
    })
}

/// The value saved when a box in the focus row is picked: its run's, else the character's.
pub fn value_for(app: &App, char_id: Option<i32>) -> String {
    match char_id {
        None => String::new(),
        Some(id) if candidates(app).iter().any(|(r, _)| r.char_id == id) => format!("run:{id}"),
        Some(id) => format!("char:{id}"),
    }
}

/// A run that can be the focus: started, not lost, its character alive.
pub fn candidates(app: &App) -> Vec<(&Run, &Char)> {
    let mut out: Vec<(&Run, &Char)> = app
        .upe
        .runs
        .values()
        .filter(|r| r.marked && r.broken.is_none())
        .filter_map(|r| app.characters.get(r.char_id).filter(|c| c.alive).map(|c| (r, c)))
        .collect();
    out.sort_by_key(|(r, _)| r.marked_at); // the oldest run first: the boxes keep their places
    out
}

/// The run picked as the focus, while it can still be one.
pub fn current<'a>(app: &'a App, props: &Properties) -> Option<(&'a Run, &'a Char)> {
    let id: i32 = props.get(KEY)?.strip_prefix("run:")?.parse().ok()?;
    candidates(app).into_iter().find(|(r, _)| r.char_id == id)
}

/// The value saved for a run as the focus (`None`: no focus).
pub fn value(char_id: Option<i32>) -> String {
    char_id.map_or(String::new(), |id| format!("run:{id}"))
}

/// Whether this mission (by "season:mission") is one the focused run can still do without being disqualified: not
/// begun by anyone (still at 0%), or begun by this run alone.
pub fn mission_open(app: &App, run: &Run, key: &str, untouched: &[String]) -> bool {
    untouched.iter().any(|k| k == key) || app.upe.missions.get(key).is_some_and(|m| m.char_id == run.char_id && m.clean && m.from_zero)
}

/// The periods added to the focus row: "<from>-<to>" (ms; `to` 0: until now), comma-separated.
pub const PERIODS_KEY: &str = "focusPeriods";
/// The runs taken out of the focus row (their boxes hidden until one is the focus again): char ids, comma-separated.
pub const HIDDEN_KEY: &str = "focusHidden";

/// A period of dungeons: from when to when they were entered (ms; `to` 0: until now).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    pub from: i64,
    pub to: i64,
}

impl Period {
    fn parse(s: &str) -> Option<Period> {
        let (a, b) = s.trim().split_once('-')?;
        Some(Period { from: a.parse().ok()?, to: b.parse().ok()? })
    }

    /// Its text in the settings.
    pub fn text(&self) -> String {
        format!("{}-{}", self.from, self.to)
    }

    /// Its box's id in the focus row: below zero, so never a character's.
    pub fn id(&self) -> i32 {
        -1 - (self.from / 1000).rem_euclid(1_000_000_000) as i32
    }

    /// Whether a dungeon entered at `start` is in it.
    pub fn holds(&self, start: i64) -> bool {
        start >= self.from && (self.to == 0 || start <= self.to)
    }
}

/// The periods added to the row, in the order added.
pub fn periods(props: &Properties) -> Vec<Period> {
    props.get(PERIODS_KEY).unwrap_or("").split(',').filter_map(Period::parse).collect()
}

/// The setting for that list.
pub fn periods_value(list: &[Period]) -> String {
    list.iter().map(Period::text).collect::<Vec<_>>().join(",")
}

/// The period the focus is on, while it is in the row.
pub fn focused_period(props: &Properties) -> Option<Period> {
    let p = Period::parse(props.get(KEY)?.strip_prefix("period:")?)?;
    periods(props).contains(&p).then_some(p)
}

/// The value saved for a period as the focus.
pub fn period_value(p: Period) -> String {
    format!("period:{}", p.text())
}

/// The players added to the focus row from the Playbag's sankey: names, comma-separated (game names have no commas).
pub const MATES_KEY: &str = "focusMates";

/// The players added to the row, in the order added.
pub fn mates(props: &Properties) -> Vec<String> {
    props.get(MATES_KEY).unwrap_or("").split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

/// The setting for that list.
pub fn mates_value(list: &[String]) -> String {
    list.join(",")
}

/// A player's box id in the focus row: below every period's, so never a character's or a period's.
pub fn mate_id(name: &str) -> i32 {
    let h = name.to_lowercase().bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    -1_000_000_001 - (h % 1_000_000_000) as i32
}

/// The player the focus is on, while they are in the row.
pub fn focused_mate(props: &Properties) -> Option<String> {
    let name = props.get(KEY)?.strip_prefix("mate:")?;
    mates(props).into_iter().find(|m| m.eq_ignore_ascii_case(name))
}

/// The value saved for a player as the focus.
pub fn mate_value(name: &str) -> String {
    format!("mate:{name}")
}

/// The runs taken out of the row.
pub fn hidden(props: &Properties) -> Vec<i32> {
    props.get(HIDDEN_KEY).unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_round_trip_and_hold() {
        let p = Period { from: 1_700_000_000_000, to: 1_700_100_000_000 };
        assert_eq!(Period::parse(&p.text()), Some(p));
        assert!(p.id() < 0);
        assert!(p.holds(p.from) && p.holds(p.to) && !p.holds(p.to + 1));
        assert!(Period { from: 5, to: 0 }.holds(i64::MAX));
        // a player's box never takes a period's id
        assert!(mate_id("Bob") < -1_000_000_000 && mate_id("bob") == mate_id("Bob"));
    }
}
