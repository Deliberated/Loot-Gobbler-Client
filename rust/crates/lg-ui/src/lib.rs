//! Loot Gobbler's window (egui), as the Java app's: its theme, the frame around the views, the views.

// painting takes a painter, the palette, a place, the content and its colours: more than seven arguments is normal here
#![allow(clippy::too_many_arguments)]

pub mod account;
pub mod battles;
pub mod caravan;
pub mod card;
pub mod characters;
pub mod charts;
pub mod chord;
pub mod classes;
pub mod damage_graph;
pub mod detail;
pub mod dialogs;
pub mod difficulty_filter;
pub mod dps;
pub mod fame_bonuses;
pub mod focus;
pub mod game_mode_wizard;
pub mod game_modes;
pub mod guide;
pub mod guild;
pub mod icons;
pub mod info;
pub mod inventory;
pub mod item_history;
pub mod jtext;
pub mod line_chart;
pub mod mode_badge;
pub mod overlay_page;
pub mod overlay_windows;
pub mod overlays;
pub mod pets;
pub mod playbag;
pub mod profile;
pub mod profile_guild;
pub mod quest_map;
pub mod quests;
pub mod radar;
pub mod route;
pub mod sankey;
pub mod scenery;
pub mod server;
pub mod settings;
pub mod shell;
pub mod social;
pub mod suggested;
pub mod suspects;
pub mod theme;
pub mod title_badge;
pub mod treemap;
pub mod welcome;
pub mod widgets;
pub mod window;
