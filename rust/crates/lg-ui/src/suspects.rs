//! The dupes and cheaters the records point at ([`lg_app::suspects`]), worked out again only when the visits or
//! runs change.

use lg_app::App;
use lg_app::suspects::{Level, Suspect};
use std::collections::HashMap;
use std::sync::Arc;

type Dupes = Arc<HashMap<i64, Level>>;
type Cheaters = Arc<HashMap<String, Suspect>>;

/// Each visit that looks duped, by its start.
pub fn dupes(ctx: &egui::Context, app: &App) -> Dupes {
    let v = &app.dungeon_visits.visits;
    let stamp = (v.len(), v.first().map_or(0, |x| x.start), v.iter().filter(|x| x.hidden).count());
    let id = egui::Id::unique("suspects-dupes");
    if let Some((s, d)) = ctx.data(|d| d.get_temp::<((usize, i64, usize), Dupes)>(id))
        && s == stamp
    {
        return d;
    }
    let d: Dupes = Arc::new(lg_app::suspects::dupes(v, &app.world.data().dungeons.event_modifiers));
    ctx.data_mut(|x| x.insert_temp(id, (stamp, d.clone())));
    d
}

/// The players the god mode rule makes suspects of, by lowercase name.
pub fn cheaters(ctx: &egui::Context, app: &App) -> Cheaters {
    let r = &app.dps_history.runs;
    let stamp = (r.len(), r.first().map_or(0, |x| x.start), r.iter().filter(|x| x.hidden).count(), app.server.reports_version);
    let id = egui::Id::unique("suspects-cheaters");
    if let Some((s, c)) = ctx.data(|d| d.get_temp::<((usize, i64, usize, u64), Cheaters)>(id))
        && s == stamp
    {
        return c;
    }
    // the rules' suspects, and the players your server's members reported (when first reported)
    let mut all = lg_app::suspects::cheaters(r);
    let reported: std::collections::HashMap<String, i64> = app
        .server
        .reports
        .iter()
        .map(|(k, x)| (k.clone(), x.notes.iter().map(|n| n.at).filter(|t| *t > 0).min().unwrap_or(x.last)))
        .collect();
    lg_app::suspects::with_reported(&mut all, r, &reported);
    let c: Cheaters = Arc::new(all);
    ctx.data_mut(|x| x.insert_temp(id, (stamp, c.clone())));
    c
}

/// The colours of the potential and the sure ones: cheaters orange and red, dupes lavender and purple.
pub fn colours(what: &str) -> (egui::Color32, egui::Color32) {
    use crate::widgets::tag_colour::{LAVENDER, ORANGE, PURPLE, RED};
    if what == "CHEATER" { (ORANGE, RED) } else { (LAVENDER, PURPLE) }
}

/// A level's tag: its words and colour ("POT. DUPE" or "POTENTIAL CHEATER", "DUPE" or "CHEATER").
pub fn tag_of(level: Level, what: &str) -> (String, egui::Color32) {
    let (potential, sure) = colours(what);
    match level {
        Level::Potential => (format!("{} {what}", if what == "DUPE" { "POT." } else { "POTENTIAL" }), potential),
        Level::Sure => (what.to_string(), sure),
    }
}

/// Whether this player (lowercase name) was in the run's boss fights, and whether the god mode rule held for them in
/// one of them.
pub fn in_run(run: &lg_app::dps_history::Run, key: &str) -> (bool, bool) {
    let mut there = false;
    for b in &run.bosses {
        for x in b.players.iter().filter(|x| !x.me && x.name.to_lowercase() == key) {
            there = true;
            if lg_app::suspects::god_mode(b, x) {
                return (true, true);
            }
        }
    }
    (there, false)
}

/// The runs kept with this player (lowercase name) in them, and in how many of those the god mode rule held for them.
pub fn runs_with(app: &App, key: &str) -> (usize, usize) {
    let (mut with, mut potential) = (0, 0);
    for r in app.dps_history.runs.iter().filter(|r| !r.hidden && !r.guild_hall) {
        let (there, flagged) = in_run(r, key);
        with += usize::from(there);
        potential += usize::from(flagged);
    }
    (with, potential)
}
