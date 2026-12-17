//! Pictures of the window without showing it, to compare with the Java app's (`oracle/UiOracle.java`): each tab
//! painted into `<out dir>/<Tab>.png`, rendered offscreen (wgpu; a software renderer will do).
//!
//!   ui-shot <out dir> <width> <height> [--data <the Java app's data folder>] [--hover x,y] [tab...]
//!
//! With `--data` the views show that folder's records (read only) and its `assets`.

fn main() {
    // the quest route's best layout at once (the app works it out beside the window and shows a quick one first)
    // SAFETY: set before any other thread starts
    unsafe { std::env::set_var("LG_LAYOUT_SYNC", "1") };
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `ui-shot skins <data dir>`: every character's look, "skin <charId> <w>x<h> <fnv of the ARGB pixels>"
    if let [cmd, dir] = args.as_slice()
        && cmd == "skins"
    {
        let dir = std::path::Path::new(dir);
        let data = lg_gamedata::GameData::load(&dir.join("assets"));
        let mut sprites = lg_gamedata::sprites::Sprites::new(&dir.join("assets"));
        let chars = lg_app::characters::Characters::import(dir);
        let mut ids: Vec<_> = chars.all().map(|c| c.char_id).collect();
        ids.sort_unstable();
        for id in ids {
            let c = chars.get(id).expect("char");
            let sprite = if c.skin > 0 { c.skin } else { c.class_type };
            let im = lg_ui::icons::skin_image(&mut sprites, &data, sprite, c.tex1, c.tex2, 96);
            let mut h: u64 = 0xcbf29ce484222325;
            for p in im.rgba.as_chunks::<4>().0 {
                for b in [p[3], p[0], p[1], p[2]] {
                    h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
                }
            }
            println!("skin {id} {}x{} {h:016x}", im.w, im.h);
        }
        return;
    }
    let [out, w, h, rest @ ..] = args.as_slice() else {
        eprintln!("usage: ui-shot <out dir> <width> <height> [--data <dir>] [tab...]");
        std::process::exit(2);
    };
    let (data, rest) = match rest {
        [flag, d, tabs @ ..] if flag == "--data" => (Some(std::path::PathBuf::from(d)), tabs),
        tabs => (None, tabs),
    };
    // `--hover x,y`: the pointer rests there (to see a tooltip)
    let (hover, tabs) = match rest {
        [flag, at, tabs @ ..] if flag == "--hover" => {
            let (x, y) = at.split_once(',').expect("--hover x,y");
            (Some(egui::pos2(x.parse().expect("x"), y.parse().expect("y"))), tabs)
        }
        tabs => (None, tabs),
    };
    // UI_SHOT_SATELLITE=1: the loot caravan's satellite mockup in the sky
    if std::env::var("UI_SHOT_SATELLITE").is_ok() {
        lg_ui::caravan::SHOW_SATELLITE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_BURN=1: the loot caravan's balloons all burning
    if std::env::var("UI_SHOT_BURN").is_ok() {
        lg_ui::caravan::ALWAYS_BURN.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_SCENERY=1: the loot caravan's surroundings and its day and night (mockup); the hour from UI_SHOT_NOW
    if std::env::var("UI_SHOT_SCENERY").is_ok_and(|v| v.trim() == "1") {
        lg_ui::scenery::SCENERY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_AHEAD=<px>: the surroundings that far along the way
    if let Some(n) = std::env::var("UI_SHOT_AHEAD").ok().and_then(|v| v.trim().parse::<i64>().ok()) {
        lg_ui::scenery::AHEAD.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_NO_FOCUS=1: the loot caravan as a whole (no zooming in on you)
    if std::env::var("UI_SHOT_NO_FOCUS").is_ok_and(|v| v.trim() == "1") {
        lg_ui::caravan::FOCUS_ON_START.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_WHEEL=<n> / UI_SHOT_ANIMAL=<n>: the loot caravan's wheels and draft animal in that style (mockups)
    if let Some(n) = std::env::var("UI_SHOT_WHEEL").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        lg_ui::caravan::WHEEL_STYLE.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(n) = std::env::var("UI_SHOT_ANIMAL").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        lg_ui::caravan::ANIMAL.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_CUSTOMIZE=1: the loot caravan's customization (mockup), its panel open
    if std::env::var("UI_SHOT_CUSTOMIZE").is_ok_and(|v| v.trim() == "1") {
        lg_ui::caravan::CUSTOMIZE_MOCKUP.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_HOLO=<s>: the loot caravan's past seasons hologram (mockup), held that far along its opening (1.4: open);
    // UI_SHOT_HOLO_SEASON=<n>: on that past season (0 the last one)
    if let Some(at) = std::env::var("UI_SHOT_HOLO").ok().and_then(|v| v.trim().parse::<f32>().ok()) {
        lg_ui::caravan::HOLO_MOCKUP.store(true, std::sync::atomic::Ordering::Relaxed);
        lg_ui::caravan::HOLO_PREVIEW.store((at * 1000.0) as u32, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_SWAP=<season>,<ms>: the lightning bringing that season's caravan down, that far in
    if let Some((k, ms)) = std::env::var("UI_SHOT_SWAP").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some((a.trim().parse::<u32>().ok()?, b.trim().parse::<u32>().ok()?))
    }) {
        lg_ui::caravan::HOLO_MOCKUP.store(true, std::sync::atomic::Ordering::Relaxed);
        lg_ui::caravan::SWAP_PREVIEW.store(k * 100_000 + ms, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(n) = std::env::var("UI_SHOT_HOLO_SEASON").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        lg_ui::caravan::HOLO_SEASON.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_LOOKS=1: the themed sets' characters in their looks (mockups)
    if std::env::var("UI_SHOT_LOOKS").is_ok_and(|v| v.trim() == "1") {
        lg_ui::inventory::THEMED_LOOKS.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_SHINY=1: the themed sets with 3+ shiny pieces held count as fully shiny (their sparkles)
    if std::env::var("UI_SHOT_SHINY").is_ok_and(|v| v.trim() == "1") {
        lg_ui::inventory::SHINY_PREVIEW.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_TETHER=<n>: the loot caravan balloons tied to their wagons in that style (mockups)
    if let Some(n) = std::env::var("UI_SHOT_TETHER").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        lg_ui::caravan::TETHER_STYLE.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_PILE_ROWS=<n>: the loot caravan's wagons piled this high before the balloon takes their items
    if let Some(n) = std::env::var("UI_SHOT_PILE_ROWS").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        lg_ui::caravan::PILE_ROWS.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    // UI_SHOT_NOW=<ms>: the views' clock (pictures of the last 24 hours of an older sample)
    let now = std::env::var("UI_SHOT_NOW")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64));
    let assets = data.as_ref().map(|d| d.join("assets")).unwrap_or_default();
    let world = lg_world::World::new(lg_gamedata::GameData::load(&assets));
    let mut app = lg_app::App::importing(world, now, data.as_deref());
    // the folder as the main player's (its other accounts' records in players/, for the account bar)
    if let Some(d) = &data {
        app.players_from(d);
    }
    // the folder's settings, then any from UI_SHOT_PROPS ("key=value" lines, e.g. "focus=run:12")
    let props = lg_app::properties::Properties::in_memory(&format!(
        "{}\n{}",
        data.as_ref().and_then(|d| std::fs::read_to_string(d.join("realmShark.properties")).ok()).unwrap_or_default(),
        std::env::var("UI_SHOT_PROPS").unwrap_or_default()
    ));
    let (w, h): (f32, f32) = (w.parse().expect("width"), h.parse().expect("height"));
    let tabs: Vec<String> = if tabs.is_empty() { lg_ui::shell::TABS.iter().map(|t| t.to_string()).collect() } else { tabs.to_vec() };
    std::fs::create_dir_all(out).expect("out dir");
    for tab in tabs {
        // "card:<charId>[:<mode>]": the loadout card "Copy as image" makes, alone; with a mode, the character in a
        // marked run of it
        let card = tab.strip_prefix("card:").map(|t| t.split_once(':').map_or((t, None), |(i, m)| (i, Some(m))));
        if let Some((id, mode)) = card.and_then(|(i, m)| i.parse::<i32>().ok().map(|i| (i, m))) {
            if let Some(mode) = mode {
                let run = app.upe.runs.get(&id).or_else(|| app.upe.runs.values().next()).cloned();
                if let Some(mut run) = run {
                    run.char_id = id;
                    run.mode = mode.to_string();
                    run.marked = true;
                    run.broken = None;
                    app.upe.runs.insert(id, run);
                }
            }
            let mut win = lg_ui::window::Window::new(&assets, props.clone());
            // UI_SHOT_THEME=<key>: the card in that theme
            win.palette = lg_ui::theme::palette(std::env::var("UI_SHOT_THEME").ok().as_deref());
            let ch = app.characters.get(id).expect("character");
            let rect = std::cell::Cell::new(egui::Rect::NOTHING);
            let mut themed = false;
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    if !themed {
                        lg_ui::theme::apply(ui.ctx(), &win.palette);
                        themed = true;
                    }
                    let rarity = win.characters.rarity(ui.ctx());
                    let ctx = ui.ctx().clone();
                    rect.set(lg_ui::card::paint(
                        ui.painter(),
                        &ctx,
                        &mut win.icons,
                        app.world.data(),
                        &rarity,
                        &win.palette,
                        ch,
                        lg_ui::card::mode_of(&app, ch.char_id),
                        egui::Pos2::ZERO,
                        lg_ui::card::SCALE,
                    ));
                });
            harness.run_steps(3);
            let img = harness.render().expect("render");
            drop(harness);
            let frame = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            let card = lg_ui::card::crop(&frame, rect.get(), 1.0, lg_ui::card::SCALE);
            let out_img = image::RgbaImage::from_raw(
                card.size[0] as u32,
                card.size[1] as u32,
                card.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect(),
            )
            .expect("image");
            out_img.save(std::path::Path::new(out).join(format!("card-{id}.png"))).expect("save");
            println!("card {id}");
            continue;
        }
        // "icon:<object id>:<size>": an object's icon alone on the panel colour (for mockups made elsewhere)
        if let Some((id, size)) = tab.strip_prefix("icon:").and_then(|r| r.split_once(':')) {
            let (id, size): (i32, f32) = (id.parse().expect("id"), size.parse().expect("size"));
            let pal = lg_ui::theme::palette(None);
            let mut win = lg_ui::window::Window::new(&assets, props.clone());
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(size, size))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    let r = ui.max_rect();
                    ui.painter().rect_filled(r, 0.0, pal.header);
                    if let Some(t) = win.icons.object(ui.ctx(), app.world.data(), id, size as u32) {
                        ui.painter().image(
                            t.id(),
                            r,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                });
            harness.run_steps(3);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join(format!("icon-{id}.png"))).expect("save");
            println!("icon {id}");
            continue;
        }
        // "badges": every game mode's badge (the C-UPE in each colour group), twice their size
        if tab == "badges" {
            let pal = lg_ui::theme::palette(None);
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    let painter = ui.painter().clone();
                    painter.rect_filled(ui.max_rect(), 0.0, pal.paper);
                    let mut modes: Vec<String> = lg_app::upe::MODES.iter().map(|m| m.to_string()).collect();
                    for g in &lg_gamedata::colours::GROUPS {
                        modes.push(lg_app::upe::with_colour(false, g));
                    }
                    modes.push(lg_app::upe::with_colour(true, &lg_gamedata::colours::GROUPS[3]));
                    use lg_gamedata::colours::Own;
                    modes.push(lg_app::upe::with_own(false, &Own { hue: 150.0, within: 20.0, r: 0.45, shade: 0.2 }));
                    modes.push(lg_app::upe::with_own(false, &Own { hue: 330.0, within: 45.0, r: 0.75, shade: 0.2 }));
                    modes.push(lg_app::upe::with_own(false, &Own { hue: 50.0, within: 20.0, r: 0.2, shade: 0.2 }));
                    for (i, m) in modes.iter().enumerate() {
                        let at = egui::pos2(30.0 + (i % 4) as f32 * 300.0, 30.0 + (i / 4) as f32 * 80.0);
                        lg_ui::mode_badge::draw(&painter, at, m, false, 2.0);
                    }
                });
            harness.run_steps(3);
            harness.render().expect("render").save(std::path::Path::new(out).join("badges.png")).expect("save");
            println!("badges");
            continue;
        }
        // "mock:route": the quest route's rework (a mockup), in three moments
        if tab == "mock:route" || tab == "mock:route-example" || tab == "mock:merge" || tab == "mock:grave" {
            let pal = lg_ui::theme::palette(None);
            let mut win = lg_ui::window::Window::new(&assets, props.clone());
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    if tab == "mock:grave" {
                        lg_ui::battles::grave_mock(ui, &pal, &mut win.icons, &app);
                    } else if tab == "mock:route" {
                        route_mock(ui, &pal, &mut win.icons, app.world.data());
                    } else if tab == "mock:merge" {
                        merge_mock(ui, &pal, &mut win.icons, app.world.data());
                    } else {
                        route_example_mock(ui, &pal, &mut win.icons, app.world.data());
                    }
                });
            harness.run_steps(6);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join(format!("{}.png", tab.replace(':', "-")))).expect("save");
            println!("route mock");
            continue;
        }
        // "mock:pour:<from>:<to>": the page tabs as gold pours from one into the other, frames from start to end
        if let Some((from, to)) = tab.strip_prefix("mock:pour:").and_then(|r| r.split_once(':')) {
            let (from, to): (usize, usize) = (from.parse().expect("from"), to.parse().expect("to"));
            let pal = lg_ui::theme::palette(None);
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, pal.sand);
                    let names = ["Items", "ST Sets", "Pops", "Log"];
                    for k in 0..=8 {
                        let t = k as f32 / 8.0;
                        let at = egui::pos2(20.0, 20.0 + k as f32 * 46.0);
                        lg_ui::widgets::segmented(ui, &pal, at, 36.0, &names, to, false, &[]);
                        lg_ui::widgets::segmented_settle(ui, at, &names, to);
                        lg_ui::widgets::pour(
                            ui,
                            &pal,
                            at,
                            36.0,
                            &names,
                            false,
                            from,
                            to,
                            t,
                            (from == 0 && to > 1).then_some((1, "Items and ST Sets")),
                        );
                    }
                });
            harness.run_steps(2);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join(format!("pour-{from}-{to}.png"))).expect("save");
            println!("pour {from} {to}");
            continue;
        }
        // "mock:melt": ways the Items and ST Sets tabs could melt together, each as frames from apart to one
        if tab == "mock:melt" {
            let pal = lg_ui::theme::palette(None);
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    let painter = ui.painter();
                    painter.rect_filled(ui.max_rect(), 0.0, pal.sand);
                    let names = ["A  liquid bridge", "B  slide together", "C  pour", "D  zipper", "E  grow over"];
                    let label_f = lg_ui::widgets::text(18.0);
                    for (k, name) in names.iter().enumerate() {
                        let y = 20.0 + k as f32 * 70.0;
                        lg_ui::jtext::draw(painter, egui::pos2(16.0, y + 18.0), egui::Align2::LEFT_CENTER, name, &label_f, pal.gold);
                        for f in 0..6 {
                            let t = f as f32 / 5.0;
                            let at = egui::pos2(200.0 + f as f32 * 215.0, y);
                            melt_frame(painter, &pal, at, k, t);
                        }
                    }
                    for f in 0..6 {
                        let t = f as f32 / 5.0;
                        lg_ui::jtext::draw(
                            painter,
                            egui::pos2(200.0 + f as f32 * 215.0 + 90.0, 20.0 + 5.0 * 70.0),
                            egui::Align2::CENTER_CENTER,
                            &format!("{:.0} %", t * 100.0),
                            &lg_ui::widgets::text(16.0),
                            pal.ink_muted,
                        );
                    }
                });
            harness.run_steps(2);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join("mock-melt.png")).expect("save");
            println!("mock melt");
            continue;
        }
        // "icons:optimize": the optimization icon's candidates, numbered: on a gold button, an idle one, and large
        if tab == "icons:optimize" {
            let pal = lg_ui::theme::palette(None);
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, h))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .wgpu()
                .build_ui(|ui| {
                    lg_ui::theme::apply(ui.ctx(), &pal);
                    let painter = ui.painter();
                    painter.rect_filled(ui.max_rect(), 0.0, pal.sand);
                    for k in 0..9usize {
                        let x = 20.0 + k as f32 * 110.0;
                        let f = lg_ui::widgets::text(18.0);
                        lg_ui::jtext::draw(
                            painter,
                            egui::pos2(x + 45.0, 18.0),
                            egui::Align2::CENTER_CENTER,
                            &format!("{}", k + 1),
                            &f,
                            pal.gold,
                        );
                        let b = egui::Rect::from_min_size(egui::pos2(x + 8.0, 40.0), egui::vec2(28.0, 28.0));
                        painter.rect(b, 0.0, pal.gold, egui::Stroke::new(1.0, pal.line), egui::StrokeKind::Inside);
                        lg_ui::widgets::optimize_icon_variant(painter, b.center(), 20.0, egui::Color32::from_rgb(0x2A, 0x20, 0x10), k);
                        let b2 = egui::Rect::from_min_size(egui::pos2(x + 50.0, 40.0), egui::vec2(28.0, 28.0));
                        painter.rect(b2, 0.0, pal.paper, egui::Stroke::new(1.0, pal.line), egui::StrokeKind::Inside);
                        lg_ui::widgets::optimize_icon_variant(painter, b2.center(), 20.0, pal.ink_muted, k);
                        lg_ui::widgets::optimize_icon_variant(painter, egui::pos2(x + 45.0, 120.0), 60.0, pal.gold, k);
                    }
                });
            harness.run_steps(2);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join("icons-optimize.png")).expect("save");
            println!("icons optimize");
            continue;
        }
        // a fresh window per picture, the Java default theme as the oracle shows it
        let mut win = lg_ui::window::Window::new(&assets, props.clone());
        win.palette = lg_ui::theme::palette(None);
        // "Server:online": connected to a made-up server, not logged in (the login form)
        app.server = Default::default();
        let dialog = match tab.as_str() {
            "Server:forgot" => Some(lg_ui::window::ServerAsk::OpenForgot("Goldwhisker".into())),
            "Server:change" => Some(lg_ui::window::ServerAsk::OpenChange),
            _ => None,
        };
        // "Guild:Member": logged in, a member's profile made from these records
        if tab == "Guild:Member" {
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.user = Some(lg_app::server::User { id: 1, ign: "Goldwhisker".into(), ..Default::default() });
            let member = lg_app::guild::Member {
                id: 1,
                ign: "Goldwhisker".into(),
                guild_rank: 40,
                last_active: now - 3_600_000,
                items: app.collection.all().count() as i64,
                finds: 771,
                fame: 108_360,
                exalts: 144,
                characters: 20,
                maxed: 15,
                ..Default::default()
            };
            let profile = lg_app::guild::MemberProfile {
                guild: "Gilded Goblins".into(),
                member,
                characters: app.characters.all().cloned().collect(),
                exalts: app.exalts.progress.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
                collection: app.collection.all().map(|(id, e)| (id.to_string(), i64::from(e.count))).collect(),
            };
            app.server.guild.member = Some((1, Some(Ok(profile))));
        }
        // "Guild:Quest Map": logged in, a map of every style (the current one half cleared, the others ended,
        // completed or barely begun)
        if tab == "Guild:Quest Map" {
            use lg_app::guild::{QuestMap, QuestMapClear, QuestMaps};
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.user = Some(lg_app::server::User { id: 1, ign: "Goldwhisker".into(), ..Default::default() });
            let dungeons: Vec<String> = [
                "Snake Pit",
                "Spider Den",
                "Pirate Cave",
                "Forest Maze",
                "Tomb of the Ancients",
                "Cultist Hideout",
                "The Shatters",
                "Oryx's Sanctuary",
            ]
            .iter()
            .map(|d| d.to_string())
            .collect();
            let map = |id: i64, style: &str, variant: i32, cleared: usize, ended: bool| QuestMap {
                id,
                name: format!("The {style} map"),
                style: style.into(),
                variant,
                dungeons: dungeons.clone(),
                clears: (0..cleared)
                    .map(|i| QuestMapClear { user_id: 1, ign: "Goldwhisker".into(), at: now - 86_400_000 + i as i64 * 3_600_000 })
                    .collect(),
                starts_at: now - 2 * 86_400_000,
                ends_at: if ended { now - 3_600_000 } else { now + 5 * 86_400_000 },
                completed_at: (cleared == 8).then_some(now - 7_200_000),
            };
            let styles = ["hex", "overworld", "oryx", "constellation", "neon", "adventure", "hunt", "hellforge"];
            app.server.guild.quest_maps = Some(Ok(QuestMaps {
                guild: "Gilded Goblins".into(),
                now,
                current: Some(map(100, "parchment", 0, 3, false)),
                past: styles
                    .iter()
                    .enumerate()
                    .map(|(i, s)| map(i as i64 + 1, s, i as i32, [3, 8, 2, 5, 3, 4, 8, 1][i], i != 0 && i != 2))
                    .collect(),
            }));
        }
        // "Guild:UPE": logged in, this data's marked game mode runs as one member's, and a guildmate's run that took
        // half of them
        if tab == "Guild:UPE" {
            use lg_app::guild::{CaravanCharacter, UpeBoard, UpeFind, UpeMember, UpeRun};
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.user = Some(lg_app::server::User { id: 1, ign: "Goldwhisker".into(), ..Default::default() });
            let runs: Vec<UpeRun> = app
                .upe
                .runs
                .values()
                .filter(|r| r.marked)
                .map(|r| {
                    let ch = app.characters.get(r.char_id);
                    UpeRun {
                        char_id: i64::from(r.char_id),
                        mode: r.mode.clone(),
                        marked_at: 0,
                        lost: r.broken.is_some(),
                        why: r.broken.clone().unwrap_or_default(),
                        lost_at: r.broken_at,
                        notes: r.notes.clone(),
                        alive: ch.is_some_and(|c| c.alive),
                        character: ch.map(|c| CaravanCharacter {
                            class_type: c.class_type,
                            class_name: c.class_name.clone(),
                            skin: c.skin,
                            tex1: c.tex1,
                            tex2: c.tex2,
                            fame: 0,
                        }),
                        gathered: r
                            .gathered
                            .iter()
                            .map(|g| UpeFind {
                                item_id: g.item,
                                enchants: g.enchants.as_ref().map_or(-1, |e| e.len() as i32),
                                r#where: g.r#where.clone(),
                                at: g.at,
                            })
                            .collect(),
                    }
                })
                .collect();
            let mut mate = runs.iter().max_by_key(|r| r.gathered.len()).cloned().unwrap_or_default();
            mate.gathered.truncate(mate.gathered.len() / 2);
            mate.lost = false;
            mate.alive = true;
            app.server.guild.upe = Some(Ok(UpeBoard {
                guild: "Gilded Goblins".into(),
                members: vec![
                    UpeMember { id: 1, ign: "Goldwhisker".into(), guild_rank: 40, runs },
                    UpeMember { id: 2, ign: "Valhirs".into(), guild_rank: 10, runs: vec![mate] },
                ],
            }));
        }
        // "Guild:Loot Caravan": logged in, this data's finds as yours, and guildmates who found a share of them (the
        // last one few enough to walk)
        // (also for a tour about it: UI_SHOT_TOUR_CARAVAN=1)
        if tab == "Guild:Loot Caravan" || (tab.starts_with("tour:") && std::env::var("UI_SHOT_TOUR_CARAVAN").is_ok()) {
            use lg_app::guild::{Caravan, CaravanCharacter, CaravanItem, CaravanMember};
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.user = Some(lg_app::server::User { id: 1, ign: "Goldwhisker".into(), ..Default::default() });
            let mut finds: Vec<(i64, CaravanItem)> = app
                .collection
                .all()
                .flat_map(|(id, e)| {
                    e.history.iter().flatten().map(move |f| {
                        (
                            f.at,
                            CaravanItem {
                                item_id: id,
                                enchants: f.enchants,
                                bag: lg_app::guild::bag_name(&f.bag),
                                time: f.time.clone(),
                                r#where: f.r#where.clone(),
                                at: f.at,
                            },
                        )
                    })
                })
                .collect();
            finds.sort_by_key(|f| std::cmp::Reverse(f.0));
            let chars: Vec<CaravanCharacter> = {
                let mut seen = std::collections::HashSet::new();
                app.characters
                    .all()
                    .filter(|c| seen.insert(c.class_type))
                    .map(|c| CaravanCharacter {
                        class_type: c.class_type,
                        class_name: c.class_name.clone(),
                        skin: c.skin,
                        tex1: c.tex1,
                        tex2: c.tex2,
                        fame: c.fame,
                    })
                    .collect()
            };
            let member = |id: i64, ign: &str, rank: i32, every: usize, cap: usize, ch: usize| {
                let items: Vec<CaravanItem> = finds.iter().skip(id as usize - 1).step_by(every).take(cap).map(|f| f.1.clone()).collect();
                let mut by_bag: Vec<(String, i64)> = Vec::new();
                for i in &items {
                    match by_bag.iter_mut().find(|b| b.0 == i.bag) {
                        Some(b) => b.1 += 1,
                        None => by_bag.push((i.bag.clone(), 1)),
                    }
                }
                CaravanMember {
                    id,
                    ign: ign.into(),
                    guild_rank: rank,
                    by_bag,
                    total: items.len() as i64,
                    last_drop: items.first().map(|i| i.time.clone()),
                    items: items.into_iter().take(120).collect(),
                    tally: Vec::new(),
                    character: chars.get(ch % chars.len().max(1)).cloned(),
                    // a few colours picked, one not
                    balloon: (id % 4 != 1).then_some((id as i32 * 2) % 9),
                    tether: None,
                    paint: (id % 3 != 0).then_some(id as i32 % 6),
                    wheels: (id % 2 == 0).then_some(id as i32 % 4),
                }
            };
            // UI_SHOT_CARAVAN_ITEMS=<n>: the first wagon with n different collectibles, found one after the other
            let mut first = member(1, "Goldwhisker", 40, 1, 160, 0);
            if let Some(n) = std::env::var("UI_SHOT_CARAVAN_ITEMS").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
                let data = app.world.data();
                let mut ids: Vec<i32> = data.items.items.iter().filter(|(_, it)| it.is_collectible()).map(|(id, _)| *id).collect();
                ids.sort_unstable();
                first.items = ids
                    .into_iter()
                    .take(n)
                    .enumerate()
                    .map(|(k, id)| CaravanItem {
                        item_id: id,
                        enchants: (k % 5) as i32,
                        bag: "White".into(),
                        time: format!("2026-01-01T{:02}:{:02}:{:02}", k / 3600, k / 60 % 60, k % 60),
                        r#where: "Lost Halls".into(),
                        at: 0,
                    })
                    .collect();
                first.total = first.items.len() as i64;
            }
            app.server.guild.caravan = Some(Ok(Caravan {
                guild: "Gilded Goblins".into(),
                range: "all".into(),
                season: Default::default(),
                animal: 0,
                members: vec![
                    first,
                    member(2, "Valhirs", 30, 2, 90, 1),
                    member(3, "Saltusk", 20, 3, 45, 2),
                    member(4, "Fendor", 10, 5, 16, 3),
                    member(5, "Orrbrix", 0, 9, 3, 4),
                ],
            }));
            // UI_SHOT_VOTE=1: the vote for the next animal open, some votes in it (yours for the llama)
            if std::env::var("UI_SHOT_VOTE").is_ok_and(|v| v.trim() == "1") {
                app.server.guild.animal_vote =
                    Some(lg_app::guild::AnimalVote { animal: 0, votes: [1, 3, 2, 0], mine: Some(2), ends: now + 4 * 86_400_000 });
                lg_ui::caravan::VOTE_PREVIEW.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            // UI_SHOT_CARAVAN_FROM=<data dir>: instead, the caravan and the guild's drop log kept in that folder, as the
            // app shows them at start (you: account 1)
            if let Ok(dir) = std::env::var("UI_SHOT_CARAVAN_FROM") {
                let dir = std::path::PathBuf::from(dir);
                app.server.guild.caravan = None;
                app.server.guild.log = lg_app::drop_log::DropLog::import(&dir);
                app.server.caravan_import(&dir);
            }
        }
        // "badge": inside a dungeon for 4:40 (the menu bar's dungeon box)
        if tab == "badge" {
            app.dungeon_visits.current = Some(lg_app::dungeon_visits::Visit::new("Snake Pit", now - 280_000));
        }
        // "Battles:mates:<start>": that visit with a guildmate the server has (as the local test server answers)
        let mates_visit = tab.strip_prefix("Battles:mates:").and_then(|t| t.parse::<i64>().ok());
        if let Some(start) = mates_visit {
            use lg_app::guild::{Looks, RunLook};
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.user = Some(lg_app::server::User { id: 1, ign: "Goldwhisker".into(), ..Default::default() });
            // a visit without an amulet save gets one: two big hits late in it, the amulet firing after them
            if let Some(v) = app.dungeon_visits.visits.iter_mut().find(|v| v.start == start)
                && v.amulet_saves.is_empty()
                && v.duration_ms > 60_000
            {
                let at = (v.duration_ms * 7 / 8) as i32;
                for (t, d) in [(at - 900, 480), (at - 150, 290)] {
                    let i = v.hit_time.partition_point(|&x| x < t);
                    v.hit_time.insert(i, t);
                    v.hit_damage.insert(i, d);
                    // by the enemy that hit you before them
                    if i <= v.hit_enemy.len() {
                        let e = v.hit_enemy[..i].iter().rev().copied().find(|&e| e > 0).unwrap_or(0);
                        v.hit_enemy.insert(i, e);
                    }
                }
                v.amulet_saves.push(at);
            }
            // and a Protective Matrix that saved you twice (another item with a save proc)
            if let Some(v) = app.dungeon_visits.visits.iter_mut().find(|v| v.start == start)
                && v.proc_item.is_empty()
            {
                v.proc_item = vec![0x483, 0x483];
                v.proc_time = vec![60_000, 300_000];
            }
            // the guildmates: the two players ranked highest on the visit's last boss beside you, else Valhirs
            let visit = app.dungeon_visits.visits.iter().find(|v| v.start == start).cloned();
            let mut mates: Vec<(String, i32, i32, i32, i32)> = visit
                .as_ref()
                .and_then(|v| lg_app::dungeon_visits::run_of(v, &app.dps_history))
                .and_then(|r| r.main_boss())
                .map(|b| {
                    b.players.iter().filter(|p| !p.me).take(2).map(|p| (p.name.clone(), p.class_type, p.skin, p.tex1, p.tex2)).collect()
                })
                .unwrap_or_default();
            if mates.is_empty() {
                mates.push(("Valhirs".into(), 782, 0, 0, 0));
            }
            app.server.mates.names = mates.iter().map(|m| m.0.to_lowercase()).collect();
            if let Some(v) = visit {
                let span = v.duration_ms.max(60_000);
                let looks = mates
                    .iter()
                    .enumerate()
                    .map(|(i, (name, class, skin, t1, t2))| {
                        // hits spread over the visit, the second mate taking fewer, a quickslot used after the big ones
                        let n = if i == 0 { 9 } else { 5 };
                        let hit_at: Vec<i64> = (0..n).map(|k| span * (k as i64 * 2 + 1 + i as i64) / (n as i64 * 2 + 2)).collect();
                        let hit_damage: Vec<i32> =
                            (0..n).map(|k| [120, 260, 90, 340, 150, 210, 80, 400, 130][k % 9] - i as i32 * 30).collect();
                        let look = RunLook {
                            player: name.clone(),
                            class_type: *class,
                            skin: *skin,
                            tex1: *t1,
                            tex2: *t2,
                            source: "visit".into(),
                            max_hp: 980 - i as i32 * 120,
                            quick_used: Some(if i == 0 { vec![2594, 2594, 2793] } else { vec![2594] }),
                            quick_at: Some(if i == 0 {
                                vec![hit_at[3] + 500, hit_at[7] + 500, hit_at[8] + 900]
                            } else {
                                vec![hit_at[3] + 700]
                            }),
                            hit_at,
                            hit_damage,
                            ..Default::default()
                        };
                        (name.to_lowercase(), vec![look])
                    })
                    .collect();
                app.server.mates.looks.insert(format!("{}/{}", v.dungeon, v.start), Looks::Got(looks));
            }
        }
        // "Profile:mates": the overview with the players of your recent runs as guildmates
        if tab == "Profile:mates" {
            let names: std::collections::HashSet<String> = app
                .dps_history
                .runs
                .iter()
                .take(20)
                .flat_map(|r| r.bosses.iter().flat_map(|b| b.players.iter()))
                .filter(|p| !p.me)
                .take(3)
                .map(|p| p.name.to_lowercase())
                .collect();
            app.server.mates.names = names;
        }
        let admin = tab == "Server:admin";
        let shown = if mates_visit.is_some() {
            "Battles".to_string()
        } else if tab == "Server:online" || dialog.is_some() || admin {
            app.server.url = "https://loot.example.com".into();
            app.server.state = lg_app::server::State::Online;
            app.server.status = Some(lg_app::server::Status {
                version: "1.4.0".into(),
                api_version: lg_app::server::API_VERSION,
                admin_claimed: true,
                registration: "approval".into(),
            });
            if admin {
                // logged in as the root admin, with made-up lists
                use lg_app::server::{IssuedToken, OpenToken, User};
                let user = |id: i64, ign: &str, role: &str, root: bool, status: &str| User {
                    id,
                    ign: ign.into(),
                    status: status.into(),
                    role: role.into(),
                    root,
                    created_at: 1_795_000_000_000 + id * 3_600_000,
                    guild: Some(if id == 9 { "Other Guild" } else { "Gobblers" }.into()),
                    last_login_at: (id != 4).then_some(1_795_200_000_000 + id * 60_000),
                    last_seen_at: (id != 4 && id != 7).then_some(1_797_800_000_000 - id * id * 4 * 86_400_000),
                    client: match id {
                        4 => String::new(),
                        _ if id % 2 == 1 => "Rust v0.0.1".into(),
                        _ => "Java v0.9.2".into(),
                    },
                };
                app.server.user = Some(user(1, "Goldwhisker", "admin", true, "active"));
                let m = &mut app.server.moderation;
                m.pending = vec![user(7, "Newbie", "user", false, "pending")];
                m.members = vec![
                    user(1, "Goldwhisker", "admin", true, "active"),
                    user(2, "Helper", "admin", false, "active"),
                    user(3, "Watcher", "moderator", false, "active"),
                    user(4, "Quiet", "user", false, "active"),
                ];
                m.tokens = vec![OpenToken {
                    id: 1,
                    note: "For Ana".into(),
                    created_by: "Goldwhisker".into(),
                    created_at: 0,
                    expires_at: Some(1_795_300_000_000),
                }];
                m.last_issued = Some(IssuedToken {
                    id: 1,
                    token: "LGM-ABCD-EFGH-IJKL-MNOP".into(),
                    note: "For Ana".into(),
                    expires_at: 1_795_300_000_000,
                });
                app.server.guild_settings.discord_webhooks = vec![lg_app::discord::Hook {
                    url: "https://discord.com/api/webhooks/1234567890/abcdefg".into(),
                    name: "Guild loot".into(),
                }];
                app.sync.phase = lg_app::sync::Phase::UpToDate;
            }
            "Server".to_string()
        } else {
            tab.clone()
        };
        // "Battles:alert": the duplicated dungeon alert over the dungeons
        if tab == "Battles:alert" {
            win.dupe_alert = Some(lg_ui::window::DupeAlert {
                dungeon: "Lost Halls".into(),
                modifiers: vec!["FEEBLEMINIONS_2".into(), "FEEBLEBOSS_3".into(), "|S".into()],
                in_a_row: 3,
                test: false,
            });
        }
        match tab.strip_prefix("Battles:run:").and_then(|t| t.parse::<i64>().ok()) {
            // a run under DPS, its latest boss open
            Some(start) => {
                win.open("Battles:dps");
                win.battles.dps.show_run(&app.dps_history, Some(start));
            }
            None => match tab.strip_prefix("Settings:dialog:").and_then(|t| t.parse::<usize>().ok()) {
                // a ping editor open over Settings
                Some(k) => {
                    win.open("Settings");
                    win.ask(lg_ui::window::Ask::OpenDialog(k));
                    win.take_asks();
                }
                None => {
                    win.open(tab.strip_prefix("switch:").and_then(|r| r.split_once(':')).map_or(shown.as_str(), |(f, _)| f));
                    // "welcome": the first start's greeting, with the offer of the Java app's records
                    if tab == "welcome" {
                        win.open("Profile");
                        win.welcome = true;
                        win.java_offer =
                            Some(lg_ui::welcome::JavaOffer { path: r"C:\Users\Someone\AppData\Roaming\LootGobbler".into(), take: true });
                    }
                    // "about": Info > About over the Profile
                    // "Inventory:st:forge": ST Sets with a set clicked whose missing piece you can forge (else one the
                    // forge makes from tokens), its class alone in the grid
                    if tab == "Inventory:st:forge" {
                        win.open("Inventory:st");
                        let data = app.world.data();
                        let stock = lg_app::st_forge::Stock::of(&app, 0);
                        let has = |id: i32| app.collection.entry(id).is_some_and(|e| e.held() > 0);
                        let plans: Vec<(&lg_gamedata::st_sets::StSet, Vec<lg_app::st_forge::Piece>)> =
                            data.st_sets.iter().map(|s| (s, stock.plan(data, s, &has))).collect();
                        let pick = plans
                            .iter()
                            .find(|(_, p)| p.iter().any(|c| c.craftable))
                            .or_else(|| plans.iter().find(|(_, p)| p.iter().any(|c| !c.tokens.is_empty())))
                            .or_else(|| plans.iter().find(|(_, p)| !p.is_empty()));
                        if let Some((s, plan)) = pick {
                            win.inventory.st_selected = Some(s.name.clone());
                            win.inventory.st_class = Some(s.class_name.clone());
                            // "Inventory:st:show": also the first spare shown beside its column
                            if std::env::var("UI_SHOT_SHOW").is_ok()
                                && let Some((k, sp)) = s.pieces.iter().enumerate().find_map(|(k, id)| {
                                    plan.iter().find(|f| f.piece == *id).and_then(|f| f.spares.first()).map(|sp| (k, sp))
                                })
                            {
                                win.inventory.st_show = Some((sp.item, k, sp.held.clone()));
                            }
                        }
                    }
                    // "Inventory:craft": the optimization on, crafting (Items and ST Sets melted under it)
                    if tab == "Inventory:craft" {
                        win.open("Inventory:optimize");
                        win.inventory.melt = true;
                    }
                    // "Inventory:melt[:<set title>]": Items and ST Sets melted (that set clicked)
                    // "Inventory:melt-themed[:<set title>]": the same with the themed sets
                    if let Some(rest) = tab.strip_prefix("Inventory:melt") {
                        win.open("Inventory");
                        win.inventory.melt = true;
                        let (themed, rest) = match rest.strip_prefix("-themed") {
                            Some(r) => (true, r),
                            None => (false, rest),
                        };
                        win.inventory.sets_themed = themed;
                        let data = app.world.data();
                        let sets = if themed { &data.themed_sets } else { &data.st_sets };
                        // ":<set title>[:<piece id>]": that set clicked (that piece alone)
                        let rest = rest.strip_prefix(':').unwrap_or("");
                        let (title, piece) = match rest.rsplit_once(':').and_then(|(t, n)| n.parse::<i32>().ok().map(|n| (t, n))) {
                            Some((t, n)) => (t, Some(n)),
                            None => (rest, None),
                        };
                        if let Some(s) = sets.iter().find(|s| s.title == title) {
                            win.inventory.st_selected = Some(s.name.clone());
                            win.inventory.st_piece = piece;
                        }
                    }
                    // "Inventory:st:set:<title>[:<piece id>]": ST Sets with that set's bar open (that piece alone)
                    if let Some(rest) = tab.strip_prefix("Inventory:st:set:") {
                        win.open("Inventory:st");
                        // the piece by its id, or "#<n>" its place in the set
                        let (title, piece) = match rest.rsplit_once(':') {
                            Some((t, p)) if p.parse::<i32>().is_ok() || p.starts_with('#') => (t, Some(p)),
                            _ => (rest, None),
                        };
                        if let Some(s) = app.world.data().st_sets.iter().find(|s| s.title == title) {
                            win.inventory.st_selected = Some(s.name.clone());
                            win.inventory.st_piece = piece.and_then(|p| match p.strip_prefix('#') {
                                Some(n) => n.parse::<usize>().ok().and_then(|n| s.pieces.get(n).copied()),
                                None => p.parse::<i32>().ok(),
                            });
                        }
                    }
                    // "Inventory:themed:set:<title>[:shiny|:plain]": Themed Sets with that set's bar open (that version picked)
                    if let Some(rest) = tab.strip_prefix("Inventory:themed:set:") {
                        win.open("Inventory:themed");
                        let (title, row) = match rest.rsplit_once(':') {
                            Some((t, "shiny")) => (t, Some(true)),
                            Some((t, "plain")) => (t, Some(false)),
                            _ => (rest, None),
                        };
                        if let Some(s) = app.world.data().themed_sets.iter().find(|s| s.title == title) {
                            win.inventory.st_selected = Some(s.name.clone());
                            win.inventory.st_row = row;
                        }
                    }
                    // "account:<box>:<setting>:<seasons>[:<played>]": the account bar open over the Profile, a box open (loot,
                    // accounts, settings; - none), in Settings a section (its index; - none), the season list open (1), and
                    // the account played if another than the one shown (the one shown then viewed)
                    if let Some(rest) = tab.strip_prefix("account:") {
                        let parts: Vec<&str> = rest.split(':').collect();
                        let num = |i: usize| parts.get(i).and_then(|v| v.parse::<usize>().ok());
                        win.open("Profile");
                        win.account.preview(num(0), num(1), parts.get(2) == Some(&"1"));
                        if let Some(live) = parts.get(3) {
                            win.account.live = live.to_string();
                        }
                    }
                    // "Game Modes:CUPE[:<group code>]": the Game Modes tab at the C-UPE variant (a colour group picked)
                    if let Some(rest) = tab.strip_prefix("Game Modes:CUPE") {
                        win.open("Game Modes");
                        win.game_modes.variant = lg_app::upe::CUPE.into();
                        if let Some(code) = rest.strip_prefix(':')
                            && let Some(g) = lg_gamedata::colours::GROUPS.iter().position(|g| g.code == code)
                        {
                            win.game_modes.colour = g;
                        }
                        // ":own:<hue>": a colour of your own
                        // ":own:<hue>[:<r %>]": a colour of your own
                        if let Some(spec) = rest.strip_prefix(":own:") {
                            let mut it = spec.split(':').filter_map(|v| v.parse::<f32>().ok());
                            win.game_modes.colour = lg_gamedata::colours::GROUPS.len();
                            if let Some(h) = it.next() {
                                win.game_modes.own.hue = h;
                            }
                            if let Some(r) = it.next() {
                                win.game_modes.own.r = r / 100.0;
                            }
                        }
                    }
                    // "pop:<ms>": the account bubble's opening, held at that many ms after the click
                    if let Some(ms) = tab.strip_prefix("pop:").and_then(|m| m.parse::<f32>().ok()) {
                        win.open("Profile");
                        win.shell.pop_preview = Some(ms / 1000.0);
                        win.account.open = true;
                        win.account.open_held = Some(ms / 1000.0);
                    }
                    // "Inventory:keys:<item id>": the Keys page with that key clicked
                    if let Some(k) = tab.strip_prefix("Inventory:keys:").and_then(|k| k.parse::<i32>().ok()) {
                        win.open("Inventory:keys");
                        win.inventory.key_selected = Some(k);
                    }
                    // "Inventory:forge:<item id>": the Forge page with that material clicked
                    if let Some(k) = tab.strip_prefix("Inventory:forge:").and_then(|k| k.parse::<i32>().ok()) {
                        win.open("Inventory:forge");
                        win.inventory.forge_selected = Some(k);
                    }
                    // "tour:<id>:<step>": a What's New tour's step over the window (-1 the greeting)
                    if let Some((id, at)) = tab.strip_prefix("tour:").and_then(|r| r.rsplit_once(':')) {
                        win.open("Profile");
                        win.tour.preview(id, at.parse().unwrap_or(-1));
                    }
                    if tab == "about" {
                        win.open("Profile");
                        let mut asks = Vec::new();
                        win.info.open("About", &mut asks);
                    }
                    if let Some(start) = mates_visit {
                        win.battles.selected = start;
                        win.battles.reveal = true;
                    }
                    if let Some(d) = dialog.clone() {
                        win.ask(lg_ui::window::Ask::Server(d));
                        win.take_asks();
                    }
                }
            },
        }
        let switch_to: std::cell::Cell<Option<String>> = std::cell::Cell::new(None);
        // "x,y" or several "x,y;x,y": clicked in turn, a few frames apart
        let click_at: Option<Vec<egui::Pos2>> = std::env::var("UI_SHOT_CLICK_AT").ok().map(|v| {
            v.split(';')
                .filter_map(|q| {
                    let (a, b) = q.split_once(',')?;
                    Some(egui::pos2(a.trim().parse().ok()?, b.trim().parse().ok()?))
                })
                .collect()
        });
        let mut harness = egui_kittest::Harness::builder()
            .with_step_dt(if tab.starts_with("switch:") || click_at.is_some() || std::env::var("UI_SHOT_ZOOM_AT").is_ok() {
                1.0 / 60.0
            } else {
                0.25
            })
            .with_size(egui::vec2(w, h))
            .with_pixels_per_point(1.0)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(|ui| {
                // the whole window, without the margin the harness puts around it
                let mut all = ui.new_child(egui::UiBuilder::new().max_rect(ui.ctx().content_rect()));
                if let Some(t) = switch_to.take() {
                    win.open(&t);
                }
                win.show(&mut all, &app, now);
            });
        harness.run_steps(3);
        // "switch:<from>:<to>": that tab shown, then the other; frames of the switch (the tab's icon flashing)
        if let Some((_, to)) = tab.strip_prefix("switch:").and_then(|r| r.split_once(':')) {
            harness.run_steps(20);
            switch_to.set(Some(to.to_string()));
            for n in 0..4 {
                harness.run_steps(if n == 0 { 2 } else { 4 });
                let img = harness.render().expect("render");
                img.save(std::path::Path::new(out).join(format!("{}-{n}.png", tab.replace(':', "-").replace(' ', "_")))).expect("save");
            }
        }
        // UI_SHOT_ZOOM_AT="x,y,lines": the pointer there, Ctrl + that many wheel lines (up: in), pictures before and after
        if let Some((at, factor)) = std::env::var("UI_SHOT_ZOOM_AT").ok().and_then(|v| {
            let p: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (p.len() == 3).then(|| (egui::pos2(p[0], p[1]), p[2]))
        }) {
            harness.run_steps(20);
            harness.input_mut().events.push(egui::Event::PointerMoved(at));
            harness.run_steps(3);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join(format!("{}-zoom0.png", tab.replace(':', "-").replace(' ', "_")))).expect("save");
            // Ctrl + wheel: up zooms in (the factor as wheel lines)
            harness.input_mut().events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, factor),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::CTRL,
            });
            harness.step();
            harness.run_steps(40);
            let img = harness.render().expect("render");
            img.save(std::path::Path::new(out).join(format!("{}-zoom1.png", tab.replace(':', "-").replace(' ', "_")))).expect("save");
        }
        // UI_SHOT_TIME=n: n more frames of the view, timed (what a frame costs, for finding lag)
        if let Some(n) = std::env::var("UI_SHOT_TIME").ok().and_then(|v| v.parse::<u32>().ok()) {
            let mut worst = 0.0f64;
            let t = std::time::Instant::now();
            for _ in 0..n {
                let f = std::time::Instant::now();
                harness.step();
                worst = worst.max(f.elapsed().as_secs_f64());
            }
            println!("{tab}: {:.1} ms a frame, worst {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64, worst * 1000.0);
        }
        // UI_SHOT_CLICK_AT="x,y": a click there once the view settled, then frames of what it sets off (60 a second)
        if let Some(points) = click_at {
            harness.run_steps(20);
            for at in points {
                for pressed in [true, false] {
                    harness.input_mut().events.push(egui::Event::PointerMoved(at));
                    harness.input_mut().events.push(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                    harness.step();
                }
                harness.run_steps(10);
            }
            for n in 0..6 {
                harness.run_steps(3);
                let img = harness.render().expect("render");
                img.save(std::path::Path::new(out).join(format!("{}-click{n}.png", tab.replace(':', "-").replace(' ', "_"))))
                    .expect("save");
            }
            // UI_SHOT_ASKS: what the clicks asked the app for (settings set), printed
            if std::env::var("UI_SHOT_ASKS").is_ok() {
                harness.run_steps(120);
                drop(harness);
                for a in win.take_asks() {
                    if let lg_ui::window::Ask::Set(k, v) = a {
                        println!("  set {k} = {v}");
                    }
                }
                continue;
            }
        }
        // a tour: the view it opened settled (bars open, the melt done), the frames placed on it
        if tab.starts_with("tour:") {
            harness.run_steps(60);
            // UI_SHOT_TOUR_CLICKS="NEXT,NEXT": its buttons pressed in turn, a picture a few frames after each
            let clicks = std::env::var("UI_SHOT_TOUR_CLICKS").unwrap_or_default();
            for (n, label) in clicks.split(',').filter(|l| !l.is_empty()).enumerate() {
                {
                    use egui_kittest::kittest::Queryable;
                    harness.get_by_label(label).click();
                }
                harness.run_steps(3);
                let img = harness.render().expect("render");
                img.save(std::path::Path::new(out).join(format!("{}-click{n}.png", tab.replace(':', "-")))).expect("save");
                println!("clicked {label}");
            }
        }
        if let Some(at) = hover {
            harness.input_mut().events.push(egui::Event::PointerMoved(at));
            harness.run_steps(2);
            // past the tooltip delay (the harness's clock moves a step at a time)
            for _ in 0..60 {
                harness.step();
            }
            println!("cursor at ({}, {}): {:?}", at.x, at.y, harness.output().platform_output.cursor_icon);
            // UI_SHOT_HOVER_CLICK="x,y": then a click there (in what the hover opened), a picture after it, and one
            // after the pointer left
            if let Some(q) = std::env::var("UI_SHOT_HOVER_CLICK").ok().and_then(|v| {
                let (a, b) = v.split_once(',')?;
                Some(egui::pos2(a.trim().parse().ok()?, b.trim().parse().ok()?))
            }) {
                for pressed in [true, false] {
                    harness.input_mut().events.push(egui::Event::PointerMoved(q));
                    harness.input_mut().events.push(egui::Event::PointerButton {
                        pos: q,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                    harness.step();
                }
                harness.run_steps(4);
                let img = harness.render().expect("render");
                img.save(std::path::Path::new(out).join(format!("{}-hoverclick.png", tab.replace(':', "-").replace(' ', "_"))))
                    .expect("save");
                harness.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(1300.0, 800.0)));
                harness.run_steps(6);
                let img = harness.render().expect("render");
                img.save(std::path::Path::new(out).join(format!("{}-hoverleft.png", tab.replace(':', "-").replace(' ', "_"))))
                    .expect("save");
            }
        }
        // UI_SHOT_DRAG="x,y": press there, move 40 px right a step at a time, and tell whether the window was asked to
        // start moving (the title bar's drag)
        if let Some((dx, dy)) = std::env::var("UI_SHOT_DRAG").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
        }) {
            let at = egui::pos2(dx, dy);
            let started = |h: &egui_kittest::Harness<'_>| {
                h.output().viewport_output.values().any(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag)))
            };
            harness.input_mut().events.push(egui::Event::PointerMoved(at));
            harness.step();
            harness.input_mut().events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            });
            harness.step();
            let mut moved = started(&harness);
            for k in 1..=8 {
                harness.input_mut().events.push(egui::Event::PointerMoved(at + egui::vec2(5.0 * k as f32, 0.0)));
                harness.step();
                moved |= started(&harness);
            }
            harness.input_mut().events.push(egui::Event::PointerButton {
                pos: at + egui::vec2(40.0, 0.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            });
            harness.run_steps(3);
            println!("drag at ({dx}, {dy}): window drag {}", if moved { "STARTED" } else { "not started" });
            drop(harness);
            for a in win.take_asks() {
                if let lg_ui::window::Ask::Set(k, v) = a {
                    println!("  set {k} = {v}");
                }
            }
            continue;
        }
        let img = harness.render().expect("render");
        let path = std::path::Path::new(out).join(format!("{}.png", tab.replace(' ', "_").replace(':', "-")));
        img.save(&path).expect("save");
        println!("tab {tab}");
    }
}

/// One frame (`t` 0 apart, 1 one) of a way (`k`) the Items and ST Sets tabs could melt together, at `at`.
fn melt_frame(painter: &egui::Painter, p: &lg_ui::theme::Palette, at: egui::Pos2, k: usize, t: f32) {
    use egui::{Color32, Rect, Stroke, StrokeKind, pos2, vec2};
    let font = lg_ui::widgets::small();
    let h = 36.0;
    let w0 = lg_ui::jtext::width(painter, "ITEMS", &font) + 30.0;
    let w1 = lg_ui::jtext::width(painter, "ST SETS", &font) + 30.0;
    let r0 = Rect::from_min_size(at, vec2(w0, h));
    let r1 = Rect::from_min_size(pos2(at.x + w0 + 8.0, at.y), vec2(w1, h));
    let gold = p.gold;
    let ease = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let box_ = |r: Rect, fill: Color32, label: &str, ink: Color32| {
        painter.rect(r, 0.0, fill, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
        lg_ui::jtext::draw(painter, r.center(), egui::Align2::CENTER_CENTER, label, &font, ink);
    };
    let one = |r: Rect, alpha: f32| {
        painter.rect(r, 0.0, gold, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
        lg_ui::jtext::draw(painter, r.center(), egui::Align2::CENTER_CENTER, "ITEMS AND ST SETS", &font, p.on_accent.gamma_multiply(alpha));
    };
    let lerp = |a: Color32, b: Color32, v: f32| lg_ui::theme::mix(b, a, f64::from(v.clamp(0.0, 1.0)));
    match k {
        // A: a molten neck grows from the middle of the gap, pinched in the middle, until it fills the gap
        0 => {
            let st = lerp(p.paper, gold, t * 2.0);
            if t >= 0.85 {
                one(r0.union(r1), ease((t - 0.85) / 0.15));
                return;
            }
            box_(r0, gold, "ITEMS", p.on_accent);
            box_(r1, st, "ST SETS", if t > 0.3 { p.on_accent } else { p.ink_soft });
            let grow = ease((t - 0.1) / 0.7);
            let (x0, x1) = (r0.right() - 1.5, r1.left() + 1.5);
            let n = 24;
            for i in 0..n {
                let u = (i as f32 + 0.5) / n as f32;
                // thick at both ends (where it sticks), thinnest in the middle
                let pinch = 1.0 - (std::f32::consts::PI * u).sin() * (1.0 - grow);
                let half = (h / 2.0 - 1.5) * grow.max(0.0).sqrt() * pinch;
                if half <= 0.0 {
                    continue;
                }
                let x = x0 + (x1 - x0) * i as f32 / n as f32;
                painter.rect_filled(
                    Rect::from_min_max(pos2(x, r0.center().y - half), pos2(x + (x1 - x0) / n as f32 + 0.5, r0.center().y + half)),
                    0.0,
                    gold,
                );
            }
        }
        // B: ST Sets slides over to Items, the seam between them fades, the name fades in
        1 => {
            let slide = ease(t / 0.6) * 8.0;
            let r1 = r1.translate(vec2(-slide, 0.0));
            if t >= 0.6 {
                let r = Rect::from_min_max(r0.min, r1.max);
                painter.rect(r, 0.0, gold, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
                // the seam fading
                let seam = 1.0 - ease((t - 0.6) / 0.25);
                painter.line_segment(
                    [pos2(r0.right(), r.top() + 2.0), pos2(r0.right(), r.bottom() - 2.0)],
                    Stroke::new(1.5, Color32::BLACK.gamma_multiply(seam)),
                );
                let names = 1.0 - ease((t - 0.6) / 0.2);
                lg_ui::jtext::draw(painter, r0.center(), egui::Align2::CENTER_CENTER, "ITEMS", &font, p.on_accent.gamma_multiply(names));
                lg_ui::jtext::draw(painter, r1.center(), egui::Align2::CENTER_CENTER, "ST SETS", &font, p.on_accent.gamma_multiply(names));
                lg_ui::jtext::draw(
                    painter,
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    "ITEMS AND ST SETS",
                    &font,
                    p.on_accent.gamma_multiply(ease((t - 0.75) / 0.25)),
                );
                return;
            }
            box_(r0, gold, "ITEMS", p.on_accent);
            box_(r1, lerp(p.paper, gold, t / 0.6), "ST SETS", if t > 0.3 { p.on_accent } else { p.ink_soft });
        }
        // C: gold pours over: a thin stream across the gap, then ST Sets fills from its left, then the gap closes
        2 => {
            if t >= 0.9 {
                one(r0.union(r1), ease((t - 0.9) / 0.1));
                return;
            }
            box_(r0, gold, "ITEMS", p.on_accent);
            box_(r1, p.paper, "ST SETS", p.ink_soft);
            let stream = ease(t / 0.25);
            let sh = 6.0 + 24.0 * ease((t - 0.55) / 0.35);
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(r0.right() - 1.5, r0.center().y - sh / 2.0),
                    pos2(r0.right() + (10.0 * stream), r0.center().y + sh / 2.0),
                ),
                3.0,
                gold,
            );
            let fill = ease((t - 0.2) / 0.5);
            if fill > 0.0 {
                let fr = Rect::from_min_size(r1.min + vec2(1.5, 1.5), vec2((r1.width() - 3.0) * fill, h - 3.0));
                painter.rect_filled(fr, 0.0, gold);
                // its front a little rounded, like something running
                painter.circle_filled(pos2(fr.right(), fr.center().y), (h - 3.0) / 2.0 * (1.0 - fill).min(0.5) * 2.0 * 0.5, gold);
                painter.rect_stroke(r1, 0.0, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
                lg_ui::jtext::draw(
                    painter,
                    r1.center(),
                    egui::Align2::CENTER_CENTER,
                    "ST SETS",
                    &font,
                    if fill > 0.5 { p.on_accent } else { p.ink_soft },
                );
            }
        }
        // D: the gap zips shut from top and bottom, a bright seam where the halves meet, fading
        3 => {
            let st = lerp(p.paper, gold, t * 2.5);
            if t >= 0.85 {
                one(r0.union(r1), ease((t - 0.85) / 0.15));
                let glow = 1.0 - ease((t - 0.85) / 0.15);
                painter.line_segment(
                    [pos2(r0.right() + 1.0, r0.center().y - 4.0), pos2(r1.left() - 1.0, r0.center().y + 4.0)],
                    Stroke::new(2.0, Color32::WHITE.gamma_multiply(glow)),
                );
                return;
            }
            box_(r0, gold, "ITEMS", p.on_accent);
            box_(r1, st, "ST SETS", if t > 0.2 { p.on_accent } else { p.ink_soft });
            let z = ease((t - 0.2) / 0.6) * (h / 2.0);
            let gap = Rect::from_min_max(pos2(r0.right() - 1.5, r0.top() + 1.5), pos2(r1.left() + 1.5, r0.bottom() - 1.5));
            painter.rect_filled(Rect::from_min_size(gap.min, vec2(gap.width(), z)), 0.0, gold);
            painter.rect_filled(Rect::from_min_max(pos2(gap.left(), gap.bottom() - z), gap.max), 0.0, gold);
            // the teeth's tips
            if z > 2.0 && z < h / 2.0 - 1.0 {
                for (y, d) in [(gap.top() + z, 1.0f32), (gap.bottom() - z, -1.0)] {
                    painter.line_segment(
                        [pos2(gap.left(), y), pos2(gap.right(), y + d * 2.0)],
                        Stroke::new(1.5, Color32::WHITE.gamma_multiply(0.7)),
                    );
                }
            }
        }
        // E: both grow toward each other and over the gap; a flash where they meet; the name
        _ => {
            if t >= 0.8 {
                one(r0.union(r1), ease((t - 0.8) / 0.2));
                return;
            }
            let g = ease(t / 0.6) * 5.0;
            let a = Rect::from_min_max(r0.min, pos2(r0.right() + g, r0.bottom()));
            let b = Rect::from_min_max(pos2(r1.left() - g, r1.top()), r1.max);
            box_(b, lerp(p.paper, gold, t * 2.0), "ST SETS", if t > 0.25 { p.on_accent } else { p.ink_soft });
            box_(a, gold, "ITEMS", p.on_accent);
            if t > 0.5 {
                let flash = 1.0 - ((t - 0.65) / 0.15).abs().min(1.0);
                let mid = (r0.right() + r1.left()) / 2.0;
                painter.rect_filled(
                    Rect::from_center_size(pos2(mid, r0.center().y), vec2(8.0 + 10.0 * flash, h - 3.0)),
                    2.0,
                    lerp(gold, Color32::WHITE, flash * 0.8),
                );
            }
        }
    }
}

// ---- quest route rework (mockup only) ----

/// A bundle of the route mockup: what one mission (or fame bonus) asks of dungeons.
enum MockTray {
    /// All of these, each with its runs.
    All(Vec<(&'static str, i32)>),
    /// One of these, so many runs (the first picked).
    OneOf(Vec<&'static str>, i32),
    /// Any so many dungeons of a difficulty: low, high, runs, a few that fit (the first the one taken), and how many
    /// of the runs flow in from another node (the dungeon picked there).
    Range(f64, f64, i32, Vec<&'static str>, i32),
}

const MOCK_CELL: f32 = 46.0;
const MOCK_ICON: f32 = 36.0;
const MOCK_TRAY_H: f32 = 74.0;
const ONE_OF_CYAN: egui::Color32 = egui::Color32::from_rgb(0x3F, 0xC4, 0xD6);

fn mock_tray_w(t: &MockTray) -> f32 {
    match t {
        MockTray::All(v) => v.len() as f32 * MOCK_CELL + 16.0,
        MockTray::OneOf(v, _) => v.len() as f32 * MOCK_CELL + (v.len() - 1) as f32 * 10.0 + 16.0,
        MockTray::Range(..) => 3.0 * 8.0 + MOCK_ICON + 120.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn mock_portal(
    painter: &egui::Painter,
    ctx: &egui::Context,
    icons: &mut lg_ui::icons::Icons,
    data: &lg_gamedata::GameData,
    name: &str,
    c: egui::Pos2,
    size: f32,
    tint: egui::Color32,
) {
    if let Some(id) = data.dungeons.portal_by_name.get(name) {
        icons.draw_portal(ctx, painter, data, *id, egui::Rect::from_center_size(c, egui::vec2(size, size)), tint);
    }
}

/// A bundle at `at`: its frame (plain: all of these; cyan with slashes: one of these; dashed: any of a difficulty),
/// the portals with their runs below. Gives its rect.
#[allow(clippy::too_many_arguments)]
fn mock_tray(
    painter: &egui::Painter,
    ctx: &egui::Context,
    icons: &mut lg_ui::icons::Icons,
    data: &lg_gamedata::GameData,
    pal: &lg_ui::theme::Palette,
    at: egui::Pos2,
    t: &MockTray,
    now: bool,
) -> egui::Rect {
    use egui::{Align2, Color32, Stroke, StrokeKind, pos2, vec2};
    let r = egui::Rect::from_min_size(at, vec2(mock_tray_w(t), MOCK_TRAY_H));
    painter.rect_filled(r, 10.0, pal.header);
    let edge = if now { pal.gold } else { pal.line };
    let small = lg_ui::widgets::text(13.0);
    let runs_f = lg_ui::theme::head(15.0);
    match t {
        MockTray::All(v) => {
            painter.rect_stroke(r, 10.0, Stroke::new(if now { 1.5 } else { 1.0 }, edge), StrokeKind::Inside);
            for (k, (name, n)) in v.iter().enumerate() {
                let c = pos2(r.left() + 8.0 + MOCK_CELL * (k as f32 + 0.5), r.top() + 8.0 + MOCK_ICON / 2.0);
                mock_portal(painter, ctx, icons, data, name, c, MOCK_ICON, Color32::WHITE);
                lg_ui::jtext::draw(painter, pos2(c.x, r.bottom() - 9.0), Align2::CENTER_BOTTOM, &format!("×{n}"), &runs_f, pal.gold);
            }
        }
        MockTray::OneOf(v, n) => {
            painter.rect_stroke(r, 10.0, Stroke::new(1.5, ONE_OF_CYAN), StrokeKind::Inside);
            lg_ui::jtext::draw(
                painter,
                pos2(r.left() + 10.0, r.top() - 3.0),
                Align2::LEFT_BOTTOM,
                &format!("ONE OF {}", v.len()),
                &lg_ui::theme::head(12.0),
                ONE_OF_CYAN,
            );
            for (k, name) in v.iter().enumerate() {
                let x = r.left() + 8.0 + k as f32 * (MOCK_CELL + 10.0) + MOCK_CELL / 2.0;
                let c = pos2(x, r.top() + 8.0 + MOCK_ICON / 2.0);
                let tint = if k == 0 { Color32::WHITE } else { Color32::from_gray(120) };
                mock_portal(painter, ctx, icons, data, name, c, MOCK_ICON, tint);
                lg_ui::jtext::draw(
                    painter,
                    pos2(x, r.bottom() - 9.0),
                    Align2::CENTER_BOTTOM,
                    &format!("0/{n}"),
                    &small,
                    if k == 0 { pal.ink } else { lg_ui::theme::fixed::MUTED },
                );
                if k + 1 < v.len() {
                    let sx = x + MOCK_CELL / 2.0 + 5.0;
                    painter.line_segment(
                        [pos2(sx + 4.0, r.top() + 14.0), pos2(sx - 4.0, r.top() + 46.0)],
                        Stroke::new(1.5, ONE_OF_CYAN.gamma_multiply(0.7)),
                    );
                }
            }
        }
        MockTray::Range(lo, hi, n, fits, fed) => {
            let mut pts = Vec::new();
            let rr = r.shrink(1.0);
            for (a, b) in [
                (rr.left_top(), rr.right_top()),
                (rr.right_top(), rr.right_bottom()),
                (rr.right_bottom(), rr.left_bottom()),
                (rr.left_bottom(), rr.left_top()),
            ] {
                pts.push(a);
                pts.push(b);
            }
            painter.extend(egui::Shape::dashed_line(
                &pts,
                Stroke::new(1.5, pal.gold.gamma_multiply(if now { 1.0 } else { 0.7 })),
                6.0,
                4.0,
            ));
            // a fan of what fits, the one taken in front
            let base = pos2(r.left() + 12.0 + 16.0 + MOCK_ICON / 2.0, r.top() + 10.0 + 16.0 + MOCK_ICON / 2.0 - 6.0);
            for (k, name) in fits.iter().enumerate().skip(1).take(2).rev() {
                let o = 8.0 * k as f32;
                mock_portal(painter, ctx, icons, data, name, base - vec2(o, o), MOCK_ICON, Color32::from_gray(130));
            }
            if let Some(f) = fits.first() {
                mock_portal(painter, ctx, icons, data, f, base, MOCK_ICON, Color32::WHITE);
            }
            let tx = r.left() + 3.0 * 8.0 + MOCK_ICON + 22.0;
            let trim = |v: f64| if (v - v.round()).abs() < 1e-9 { format!("{}", v.round() as i64) } else { format!("{v}") };
            lg_ui::jtext::draw(
                painter,
                pos2(tx, r.top() + 10.0),
                Align2::LEFT_TOP,
                &format!("×{}", n - fed),
                &lg_ui::theme::head(24.0),
                pal.gold,
            );
            lg_ui::jtext::draw(
                painter,
                pos2(tx, r.top() + 38.0),
                Align2::LEFT_TOP,
                &format!("any {}–{}", trim(*lo), trim(*hi)),
                &small,
                pal.ink_soft,
            );
            if *fed > 0 {
                lg_ui::jtext::draw(
                    painter,
                    pos2(tx, r.top() + 54.0),
                    Align2::LEFT_TOP,
                    &format!("+{fed} flow in"),
                    &small,
                    lg_ui::theme::fixed::GREEN,
                );
            }
        }
    }
    r
}

/// A reward box: its items, the points or fame below.
#[allow(clippy::too_many_arguments)]
fn mock_reward(
    painter: &egui::Painter,
    ctx: &egui::Context,
    icons: &mut lg_ui::icons::Icons,
    data: &lg_gamedata::GameData,
    pal: &lg_ui::theme::Palette,
    at: egui::Pos2,
    items: &[i32],
    choice: &[i32],
    line: &str,
    big: bool,
) -> egui::Rect {
    use egui::{Align2, Color32, Stroke, StrokeKind, pos2, vec2};
    let r = egui::Rect::from_min_size(at, vec2(210.0, MOCK_TRAY_H));
    painter.rect_filled(r, 8.0, pal.gold.gamma_multiply(0.16));
    painter.rect_stroke(r, 8.0, Stroke::new(2.0, pal.gold), StrokeKind::Inside);
    lg_ui::jtext::draw(painter, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, "★", &lg_ui::widgets::text(18.0), pal.gold);
    let x0 = r.left() + 36.0;
    if big {
        lg_ui::jtext::draw(painter, pos2(x0, r.center().y), Align2::LEFT_CENTER, line, &lg_ui::theme::head(22.0), pal.gold);
        return r;
    }
    let mut x = x0;
    for id in items {
        if let Some(t) = icons.object(ctx, data, *id, 32) {
            painter.image(t.id(), egui::Rect::from_min_size(pos2(x, r.top() + 8.0), vec2(32.0, 32.0)), lg_ui::detail::uv(), Color32::WHITE);
        }
        x += 38.0;
    }
    if !choice.is_empty() {
        let ir = egui::Rect::from_min_size(pos2(x + 10.0, r.top() + 8.0), vec2(32.0, 32.0));
        for (b, id) in choice.iter().enumerate().skip(1).take(2).rev() {
            if let Some(t) = icons.object(ctx, data, *id, 32) {
                painter.image(t.id(), ir.translate(-vec2(4.0, 4.0) * b as f32), lg_ui::detail::uv(), Color32::from_gray(160));
            }
        }
        if let Some(t) = icons.object(ctx, data, choice[0], 32) {
            painter.image(t.id(), ir, lg_ui::detail::uv(), Color32::WHITE);
        }
    }
    lg_ui::jtext::draw(painter, pos2(x0, r.bottom() - 13.0), Align2::LEFT_CENTER, line, &lg_ui::widgets::text(13.0), pal.gold);
    r
}

/// A line from a bundle to what it opens (or a reward), bowed, an arrow at its end.
fn mock_link(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, color: egui::Color32, dashed: bool) {
    use egui::{Stroke, pos2};
    let dx = ((b.x - a.x) * 0.5).max(30.0);
    let (c1, c2) = (pos2(a.x + dx, a.y), pos2(b.x - dx, b.y));
    let pts: Vec<egui::Pos2> = (0..=40)
        .map(|i| {
            let t = i as f32 / 40.0;
            let u = 1.0 - t;
            (a.to_vec2() * (u * u * u) + c1.to_vec2() * (3.0 * u * u * t) + c2.to_vec2() * (3.0 * u * t * t) + b.to_vec2() * (t * t * t))
                .to_pos2()
        })
        .collect();
    if dashed {
        painter.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5, color), 5.0, 4.0));
    } else {
        painter.add(egui::Shape::line(pts, Stroke::new(2.0, color)));
    }
    let tip = pos2(b.x, b.y);
    painter.add(egui::Shape::convex_polygon(
        vec![tip, pos2(tip.x - 9.0, tip.y - 5.0), pos2(tip.x - 9.0, tip.y + 5.0)],
        color,
        Stroke::NONE,
    ));
}

/// The legend over a mockup.
fn mock_legend(painter: &egui::Painter, pal: &lg_ui::theme::Palette) {
    use egui::{Align2, pos2, vec2};
    let line = pal.gold.gamma_multiply(0.6);
    let note = lg_ui::widgets::text(14.0);
    let mut lx = 40.0;
    let ly = 26.0;
    for (t, c, dashed) in
        [("All of these (one mission's)", pal.line, false), ("One of these", ONE_OF_CYAN, false), ("Any of a difficulty", pal.gold, true)]
    {
        let r = egui::Rect::from_min_size(pos2(lx, ly - 9.0), vec2(28.0, 18.0));
        if dashed {
            let pts = vec![
                r.left_top(),
                r.right_top(),
                r.right_top(),
                r.right_bottom(),
                r.right_bottom(),
                r.left_bottom(),
                r.left_bottom(),
                r.left_top(),
            ];
            painter.extend(egui::Shape::dashed_line(&pts, egui::Stroke::new(1.5, c), 4.0, 3.0));
        } else {
            painter.rect_stroke(r, 5.0, egui::Stroke::new(1.5, c), egui::StrokeKind::Inside);
        }
        let tr = lg_ui::jtext::draw(painter, pos2(lx + 36.0, ly), Align2::LEFT_CENTER, t, &note, pal.ink_soft);
        lx = tr.right() + 30.0;
    }
    mock_link(painter, pos2(lx, ly), pos2(lx + 50.0, ly), line, false);
    let tr = lg_ui::jtext::draw(painter, pos2(lx + 60.0, ly), Align2::LEFT_CENTER, "opens / brings", &note, pal.ink_soft);
    mock_link(painter, pos2(tr.right() + 30.0, ly), pos2(tr.right() + 80.0, ly), line, true);
    lg_ui::jtext::draw(painter, pos2(tr.right() + 90.0, ly), Align2::LEFT_CENTER, "its runs count there too", &note, pal.ink_soft);
}

/// A moment's title, "NOW" below it.
fn mock_title(painter: &egui::Painter, pal: &lg_ui::theme::Palette, top: f32, title: &str) {
    use egui::{Align2, pos2};
    lg_ui::jtext::draw(painter, pos2(40.0, top), Align2::LEFT_TOP, title, &lg_ui::theme::head(17.0), pal.gold);
    lg_ui::jtext::draw(painter, pos2(40.0, top + 26.0), Align2::LEFT_TOP, "NOW", &lg_ui::theme::head(13.0), lg_ui::theme::fixed::GREEN);
}

/// The rework's route for the goals tracked now (Echoes of Winter, The Frostbound Depths, Tunnel Rat, Travel of the
/// Decade), in three moments: now, once the first bundle is done, once the difficulty 5.5–10 runs are done. The
/// Spectral Penitentiary runs split: one for Travel of the Decade too, the other four for The Frostbound Depths.
fn route_mock(ui: &egui::Ui, pal: &lg_ui::theme::Palette, icons: &mut lg_ui::icons::Icons, data: &lg_gamedata::GameData) {
    use egui::{Align2, pos2, vec2};
    let painter = ui.painter();
    let ctx = ui.ctx().clone();
    painter.rect_filled(ui.max_rect(), 0.0, pal.paper);
    let line = pal.gold.gamma_multiply(0.6);
    mock_legend(painter, pal);
    let tunnel_all: Vec<(&str, i32)> = vec![
        ("Pirate Cave", 1),
        ("Forbidden Jungle", 1),
        ("Snake Pit", 1),
        ("Undead Lair", 1),
        ("Manor of the Immortals", 1),
        ("Ocean Trench", 1),
        ("Tomb of the Ancients", 1),
    ];
    let travel_all: Vec<(&str, i32)> = [
        "The Hive",
        "Toxic Sewers",
        "Cursed Library",
        "Puppet Master's Encore",
        "Sulfurous Wetlands",
        "Mountain Temple",
        "The Third Dimension",
        "Secluded Thicket",
        "High Tech Terror",
        "The Nest",
        "Lost Halls",
        "The Void",
    ]
    .into_iter()
    .map(|n| (n, 1))
    .collect();
    let choice = || MockTray::OneOf(vec!["Cnidarian Reef", "The Crawling Depths", "Parasite Chambers"], 3);
    let blizzard = |fed: i32| MockTray::Range(5.5, 10.0, 4, vec!["Lair of Shaitan", "The Nest", "Cultist Hideout"], fed);
    let spectral = || MockTray::All(vec![("Spectral Penitentiary", 1)]);
    let frost = || MockTray::Range(7.0, 10.0, 5, vec!["Spectral Penitentiary", "Lost Halls", "The Void"], 1);
    let small = lg_ui::widgets::text(12.0);
    let (c0, c1, c2, c3, cr) = (40.0, 470.0, 730.0, 860.0, 1150.0);
    let block = 470.0;
    for state in 0..3 {
        let top = 70.0 + state as f32 * block;
        let title =
            ["1 · Now", "2 · Abyss of Demons and Puppet Master's Theatre done", "3 · The four runs of difficulty 5.5–10 done too"][state];
        mock_title(painter, pal, top, title);
        let y = top + 70.0;
        let r1 = mock_reward(painter, &ctx, icons, data, pal, pos2(cr, y), &[65280, 64926], &[], "+5,000,000 BXP", false);
        let r2 = mock_reward(painter, &ctx, icons, data, pal, pos2(cr, y + 100.0), &[64911], &[751, 814, 47361], "+7,500,000 BXP", false);
        let r3 = mock_reward(painter, &ctx, icons, data, pal, pos2(cr, y + 200.0), &[], &[], "+3,000 Fame", true);
        let r4 = mock_reward(painter, &ctx, icons, data, pal, pos2(cr, y + 300.0), &[], &[], "+5,000 Fame", true);
        let into = |r: egui::Rect| pos2(r.left() - 3.0, r.center().y);
        let out = |r: egui::Rect| pos2(r.right(), r.center().y);
        let below = |r: egui::Rect| pos2(r.center().x, r.bottom());
        // the columns of this moment: the bundles from the left, the split Spectral Penitentiary run, the rest
        let (ch_at, bl_at, sp_at, fr_at) = match state {
            0 => (Some(pos2(c1, y)), Some(pos2(c1, y + 100.0)), pos2(c2, y + 100.0), pos2(c3, y + 100.0)),
            1 => (Some(pos2(c0, y)), Some(pos2(c0, y + 100.0)), pos2(c1, y + 100.0), pos2(c1 + 130.0, y + 100.0)),
            _ => (Some(pos2(c0, y)), None, pos2(c0, y + 100.0), pos2(c0 + 130.0, y + 100.0)),
        };
        let tunnel = mock_tray(painter, &ctx, icons, data, pal, pos2(c0, y + 200.0), &MockTray::All(tunnel_all.clone()), true);
        let travel = mock_tray(painter, &ctx, icons, data, pal, pos2(c0, y + 300.0), &MockTray::All(travel_all.clone()), true);
        let ch = ch_at.map(|at| mock_tray(painter, &ctx, icons, data, pal, at, &choice(), at.x == c0));
        let bl = bl_at.map(|at| mock_tray(painter, &ctx, icons, data, pal, at, &blizzard(3), at.x == c0));
        let sp = mock_tray(painter, &ctx, icons, data, pal, sp_at, &spectral(), sp_at.x == c0);
        let fr = mock_tray(painter, &ctx, icons, data, pal, fr_at, &frost(), false);
        if state == 0 {
            let night = mock_tray(
                painter,
                &ctx,
                icons,
                data,
                pal,
                pos2(c0, y + 45.0),
                &MockTray::All(vec![("Abyss of Demons", 1), ("Puppet Master's Theatre", 1)]),
                true,
            );
            if let Some(ch) = ch {
                mock_link(painter, out(night), into(ch), line, false);
            }
            if let Some(bl) = bl {
                mock_link(painter, out(night), into(bl), line, false);
            }
            // Abyss of Demons counts for Tunnel Rat too: from its portal
            let abyss = pos2(night.left() + 8.0 + MOCK_CELL * 0.5, night.bottom());
            mock_link(painter, abyss + vec2(0.0, -2.0), pos2(tunnel.right() + 40.0, tunnel.top() + 18.0), line, true);
            lg_ui::jtext::draw(
                painter,
                pos2(tunnel.right() + 44.0, tunnel.top() + 18.0),
                Align2::LEFT_CENTER,
                "(Abyss counts)",
                &small,
                lg_ui::theme::fixed::MUTED,
            );
        }
        if let Some(ch) = ch {
            mock_link(painter, out(ch), into(r1), line, false);
            // the dungeon picked: its runs count for Travel of the Decade too
            mock_link(painter, pos2(ch.left() + 8.0 + MOCK_CELL * 0.5, ch.bottom()), pos2(r4.left() - 3.0, r4.top() + 16.0), line, true);
            if let Some(bl) = bl {
                mock_link(painter, pos2(ch.right(), ch.bottom() - 16.0), pos2(bl.right() + 3.0, bl.top() + 16.0), line, true);
            }
        }
        if let Some(bl) = bl {
            mock_link(painter, out(bl), into(sp), line, false);
        }
        // the split: one Spectral Penitentiary run for both, then four more of any 7–10
        mock_link(painter, out(sp), into(fr), line, false);
        mock_link(painter, below(sp), pos2(r4.left() - 3.0, r4.top() + 30.0), line, true);
        lg_ui::jtext::draw(
            painter,
            pos2(sp.center().x, sp.top() - 3.0),
            Align2::CENTER_BOTTOM,
            "1 of the 5",
            &small,
            lg_ui::theme::fixed::MUTED,
        );
        mock_link(painter, out(fr), into(r2), line, false);
        mock_link(painter, out(tunnel), into(r3), line, false);
        mock_link(painter, out(travel), into(r4), line, false);
        if state < 2 {
            painter.line_segment([pos2(c0, top + block - 14.0), pos2(cr + 210.0, top + block - 14.0)], egui::Stroke::new(1.0, pal.line));
        }
    }
}

/// The user's example: three rewards; red, yellow and green for the first (green two separate runs), yellow opening
/// blue (the second) too, grey for the third; in three moments: now, red done, green done.
fn route_example_mock(ui: &egui::Ui, pal: &lg_ui::theme::Palette, icons: &mut lg_ui::icons::Icons, data: &lg_gamedata::GameData) {
    use egui::{Align2, pos2};
    let painter = ui.painter();
    let ctx = ui.ctx().clone();
    painter.rect_filled(ui.max_rect(), 0.0, pal.paper);
    let line = pal.gold.gamma_multiply(0.6);
    mock_legend(painter, pal);
    let all = |v: &[&'static str]| MockTray::All(v.iter().map(|n| (*n, 1)).collect());
    // red: three for one mission; yellow: the mission after it; green: two runs, split; blue; grey
    let red = || all(&["Pirate Cave", "Forest Maze", "Spider Den"]);
    let yellow = || all(&["Undead Lair"]);
    let green = || all(&["Snake Pit"]);
    let blue = || all(&["Mad Lab"]);
    let grey_a = || all(&["Haunted Cemetery"]);
    let grey_b = || all(&["Abyss of Demons"]);
    let small = lg_ui::widgets::text(12.0);
    let cr = 1150.0;
    let block = 360.0;
    for state in 0..3 {
        let top = 70.0 + state as f32 * block;
        let title =
            ["Your example · 1 · Now", "2 · Red done: yellow is next", "3 · Green done too: yellow points on to the last for reward 3"]
                [state];
        mock_title(painter, pal, top, title);
        let y = top + 60.0;
        let reward = |k: usize| {
            let r = egui::Rect::from_min_size(pos2(cr, y + k as f32 * 100.0), egui::vec2(210.0, MOCK_TRAY_H));
            painter.rect_filled(r, 8.0, pal.gold.gamma_multiply(0.16));
            painter.rect_stroke(r, 8.0, egui::Stroke::new(2.0, pal.gold), egui::StrokeKind::Inside);
            lg_ui::jtext::draw(
                painter,
                pos2(r.left() + 12.0, r.center().y),
                Align2::LEFT_CENTER,
                "★",
                &lg_ui::widgets::text(18.0),
                pal.gold,
            );
            lg_ui::jtext::draw(
                painter,
                pos2(r.left() + 36.0, r.center().y),
                Align2::LEFT_CENTER,
                &format!("Reward {}", k + 1),
                &lg_ui::theme::head(20.0),
                pal.gold,
            );
            r
        };
        let (r1, r2, r3) = (reward(0), reward(1), reward(2));
        let into = |r: egui::Rect| pos2(r.left() - 3.0, r.center().y);
        let out = |r: egui::Rect| pos2(r.right(), r.center().y);
        let gy = y + 200.0;
        let ga = mock_tray(painter, &ctx, icons, data, pal, pos2(40.0, gy), &grey_a(), true);
        match state {
            0 => {
                let rd = mock_tray(painter, &ctx, icons, data, pal, pos2(40.0, y), &red(), true);
                let ye = mock_tray(painter, &ctx, icons, data, pal, pos2(300.0, y), &yellow(), false);
                // green: two separate runs of it, each its own box in the flow
                let g1 = mock_tray(painter, &ctx, icons, data, pal, pos2(620.0, y), &green(), false);
                let g2 = mock_tray(painter, &ctx, icons, data, pal, pos2(690.0, y), &green(), false);
                let bl = mock_tray(painter, &ctx, icons, data, pal, pos2(560.0, y + 100.0), &blue(), false);
                let gb = mock_tray(painter, &ctx, icons, data, pal, pos2(820.0, gy), &grey_b(), false);
                mock_link(painter, out(rd), into(ye), line, false);
                mock_link(painter, out(ye), into(g1), line, false);
                mock_link(painter, out(g1), into(g2), line, false);
                mock_link(painter, out(g2), into(r1), line, false);
                mock_link(painter, out(ye), into(bl), line, false);
                mock_link(painter, out(bl), into(r2), line, false);
                mock_link(painter, out(ga), pos2(g1.left() - 3.0, g1.bottom() - 14.0), line, false);
                mock_link(painter, out(ga), into(gb), line, false);
                mock_link(painter, pos2(g2.center().x, g2.bottom()), pos2(gb.left() - 3.0, gb.top() + 16.0), line, false);
                mock_link(painter, out(gb), into(r3), line, false);
                lg_ui::jtext::draw(
                    painter,
                    pos2(g1.right() + 2.0, g1.top() - 3.0),
                    Align2::CENTER_BOTTOM,
                    "two runs",
                    &small,
                    lg_ui::theme::fixed::MUTED,
                );
            }
            1 => {
                let ye = mock_tray(painter, &ctx, icons, data, pal, pos2(40.0, y), &yellow(), true);
                let g1 = mock_tray(painter, &ctx, icons, data, pal, pos2(620.0, y), &green(), false);
                let g2 = mock_tray(painter, &ctx, icons, data, pal, pos2(690.0, y), &green(), false);
                let bl = mock_tray(painter, &ctx, icons, data, pal, pos2(560.0, y + 100.0), &blue(), false);
                let gb = mock_tray(painter, &ctx, icons, data, pal, pos2(820.0, gy), &grey_b(), false);
                mock_link(painter, out(ye), into(g1), line, false);
                mock_link(painter, out(g1), into(g2), line, false);
                mock_link(painter, out(g2), into(r1), line, false);
                mock_link(painter, out(ye), into(bl), line, false);
                mock_link(painter, out(bl), into(r2), line, false);
                mock_link(painter, out(ga), pos2(g1.left() - 3.0, g1.bottom() - 14.0), line, false);
                mock_link(painter, out(ga), into(gb), line, false);
                mock_link(painter, pos2(g2.center().x, g2.bottom()), pos2(gb.left() - 3.0, gb.top() + 16.0), line, false);
                mock_link(painter, out(gb), into(r3), line, false);
            }
            _ => {
                let ye = mock_tray(painter, &ctx, icons, data, pal, pos2(40.0, y), &yellow(), true);
                let bl = mock_tray(painter, &ctx, icons, data, pal, pos2(560.0, y + 100.0), &blue(), false);
                let gb = mock_tray(painter, &ctx, icons, data, pal, pos2(820.0, gy), &grey_b(), false);
                // yellow (reward 1's) now leads straight to the last for reward 3; grey on to reward 1
                mock_link(painter, out(ye), into(r1), line, false);
                mock_link(painter, out(ye), into(bl), line, false);
                mock_link(painter, pos2(ye.center().x, ye.bottom()), pos2(gb.left() - 3.0, gb.top() + 16.0), line, false);
                mock_link(painter, out(bl), into(r2), line, false);
                mock_link(painter, out(ga), pos2(r1.left() - 3.0, r1.bottom() - 14.0), line, false);
                mock_link(painter, out(ga), into(gb), line, false);
                mock_link(painter, out(gb), into(r3), line, false);
            }
        }
        if state < 2 {
            painter.line_segment([pos2(40.0, top + block - 14.0), pos2(cr + 210.0, top + block - 14.0)], egui::Stroke::new(1.0, pal.line));
        }
    }
}

// ---- how lines could meet at the rewards (mockups) ----

const M_PINK: egui::Color32 = egui::Color32::from_rgb(0xE0, 0x67, 0x9C);
const M_GREEN: egui::Color32 = egui::Color32::from_rgb(0x7F, 0xD0, 0x5A);
const M_BLUE: egui::Color32 = egui::Color32::from_rgb(0x5A, 0x8C, 0xF0);

/// Points along a cubic from `a` to `b`, leaving and arriving level.
fn m_s(a: egui::Pos2, b: egui::Pos2) -> Vec<egui::Pos2> {
    let dx = (b.x - a.x) * 0.5;
    let (c1, c2) = (egui::pos2(a.x + dx, a.y), egui::pos2(b.x - dx, b.y));
    (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let u = 1.0 - t;
            (a.to_vec2() * (u * u * u) + c1.to_vec2() * (3.0 * u * u * t) + c2.to_vec2() * (3.0 * u * t * t) + b.to_vec2() * (t * t * t))
                .to_pos2()
        })
        .collect()
}

/// An orthogonal line with rounded corners: right from `a`, down/up at `x_turn`, right into `b` (a metro map's).
fn m_metro(a: egui::Pos2, b: egui::Pos2, x_turn: f32) -> Vec<egui::Pos2> {
    let r = 14.0f32.min((b.y - a.y).abs() / 2.0);
    if (b.y - a.y).abs() < 1.0 {
        return vec![a, b];
    }
    let s = if b.y > a.y { 1.0 } else { -1.0 };
    let mut v = vec![a, egui::pos2(x_turn - r, a.y)];
    for i in 0..=6 {
        let t = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
        v.push(egui::pos2(x_turn - r + r * t.sin(), a.y + s * (r - r * t.cos())));
    }
    v.push(egui::pos2(x_turn, b.y - s * r));
    for i in 0..=6 {
        let t = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
        v.push(egui::pos2(x_turn + r - r * t.cos(), b.y - s * r + s * r * t.sin()));
    }
    v.push(b);
    v
}

/// A line to draw: its points, colour, width, whether dashed.
type MLine = (Vec<egui::Pos2>, egui::Color32, f32, bool);

fn m_line(ls: &mut Vec<MLine>, pts: Vec<egui::Pos2>, c: egui::Color32, w: f32) {
    ls.push((pts, c, w, false));
}

fn m_dashed(ls: &mut Vec<MLine>, pts: Vec<egui::Pos2>, c: egui::Color32) {
    ls.push((pts, c, 1.5, true));
}

fn m_len(v: &[egui::Pos2]) -> f32 {
    v.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}

/// Where two segments cross (the share along the first), if they do.
fn m_cross(a: egui::Pos2, b: egui::Pos2, c: egui::Pos2, d: egui::Pos2) -> Option<f32> {
    let (r, s) = (b - a, d - c);
    let den = r.x * s.y - r.y * s.x;
    if den.abs() < 1e-6 {
        return None;
    }
    let t = ((c.x - a.x) * s.y - (c.y - a.y) * s.x) / den;
    let u = ((c.x - a.x) * r.y - (c.y - a.y) * r.x) / den;
    (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then_some(t)
}

/// Every line drawn; where two cross, the one giving way arches over the other: a dashed one over a solid one, of
/// two alike the shorter over the longer. Crossings close together along a line share one arch; an arch follows the
/// line (from a point a little before the crossing to one a little after, along the line), so a corner cannot twist it.
fn m_draw_lines(painter: &egui::Painter, ls: &[MLine]) {
    const HOP: f32 = 7.0;
    let mut order: Vec<usize> = (0..ls.len()).collect();
    order.sort_by(|a, b| ls[*a].3.cmp(&ls[*b].3).then(m_len(&ls[*b].0).total_cmp(&m_len(&ls[*a].0))));
    for (rank, &i) in order.iter().enumerate() {
        let (pts, col, w, dashed) = &ls[i];
        let above: Vec<&Vec<egui::Pos2>> = order[..rank].iter().map(|&j| &ls[j].0).collect();
        // the distance along the line of each point, and of each crossing with a line that has way
        let mut at = vec![0.0f32];
        for s in pts.windows(2) {
            at.push(at.last().copied().unwrap_or(0.0) + (s[1] - s[0]).length());
        }
        let total = at.last().copied().unwrap_or(0.0);
        let mut hits: Vec<f32> = Vec::new();
        for (k, s) in pts.windows(2).enumerate() {
            for o in &above {
                for os in o.windows(2) {
                    if let Some(t) = m_cross(s[0], s[1], os[0], os[1]) {
                        hits.push(at[k] + (at[k + 1] - at[k]) * t);
                    }
                }
            }
        }
        // (lines meeting where they start or end, as at a merge point, do not cross)
        hits.retain(|h| *h > 16.0 && *h < total - 16.0);
        hits.sort_by(f32::total_cmp);
        // the spans to arch over (close crossings: one span)
        let mut spans: Vec<(f32, f32)> = Vec::new();
        for h in hits {
            let (s0, s1) = ((h - HOP).max(0.0), (h + HOP).min(total));
            match spans.last_mut() {
                Some(last) if s0 <= last.1 + 4.0 => last.1 = s1,
                _ => spans.push((s0, s1)),
            }
        }
        let point_at = |d: f32| -> egui::Pos2 {
            for k in 0..pts.len() - 1 {
                if d <= at[k + 1] || k == pts.len() - 2 {
                    let seg = (at[k + 1] - at[k]).max(1e-6);
                    return pts[k] + (pts[k + 1] - pts[k]) * ((d - at[k]) / seg).clamp(0.0, 1.0);
                }
            }
            pts[pts.len() - 1]
        };
        let mut out: Vec<egui::Pos2> = Vec::new();
        let mut span = 0;
        for k in 0..pts.len() {
            // the arches before this point
            while span < spans.len() && spans[span].1 <= at[k] {
                let (s0, s1) = spans[span];
                let (p0, p1) = (point_at(s0), point_at(s1));
                let chord = p1 - p0;
                let len = chord.length().max(1e-6);
                let dir = chord / len;
                // bulging up (or left where the chord is upright)
                let mut n = egui::vec2(dir.y, -dir.x);
                if n.y > 0.0 || (n.y.abs() < 1e-3 && n.x > 0.0) {
                    n = -n;
                }
                let h = HOP.min(len * 0.6);
                for q in 0..=10 {
                    let ang = std::f32::consts::PI * q as f32 / 10.0;
                    out.push(p0 + chord * (0.5 - 0.5 * ang.cos()) + n * h * ang.sin());
                }
                span += 1;
            }
            // a point inside a span is left out
            if spans.iter().any(|(s0, s1)| at[k] > *s0 && at[k] < *s1) {
                continue;
            }
            out.push(pts[k]);
        }
        if *dashed {
            painter.extend(egui::Shape::dashed_line(&out, egui::Stroke::new(*w, *col), 5.0, 4.0));
        } else {
            painter.add(egui::Shape::line(out, egui::Stroke::new(*w, *col)));
        }
    }
}

/// The chosen way (D with B's merging): straight lanes with rounded corners through the gaps between the rows; the
/// lines of one reward run side by side and flow smoothly into one line (thicker, as it carries several) just before
/// the reward; a reward with one line gets that line as it is. Crossings arch; none at a corner.
fn merge_mock(ui: &egui::Ui, pal: &lg_ui::theme::Palette, icons: &mut lg_ui::icons::Icons, data: &lg_gamedata::GameData) {
    use egui::{Align2, pos2};
    let painter = ui.painter();
    let ctx = ui.ctx().clone();
    painter.rect_filled(ui.max_rect(), 0.0, pal.paper);
    let o = pos2(30.0, 20.0);
    lg_ui::jtext::draw(
        painter,
        o,
        Align2::LEFT_TOP,
        "90° corners, as few bends as can be; a line joins the one already carrying more (thicker as lines become one)",
        &lg_ui::theme::head(16.0),
        pal.gold,
    );
    let y = o.y + 50.0;
    let (cx1, cx2, cxr) = (o.x, o.x + 330.0, o.x + 830.0);
    let a = mock_tray(painter, &ctx, icons, data, pal, pos2(cx1, y), &MockTray::All(vec![("Abyss of Demons", 1)]), true);
    let b = mock_tray(painter, &ctx, icons, data, pal, pos2(cx1, y + 130.0), &MockTray::All(vec![("Spectral Penitentiary", 1)]), true);
    let c = mock_tray(
        painter,
        &ctx,
        icons,
        data,
        pal,
        pos2(cx1, y + 260.0),
        &MockTray::All(vec![("The Hive", 1), ("Toxic Sewers", 1), ("Cursed Library", 1)]),
        true,
    );
    let m = mock_tray(
        painter,
        &ctx,
        icons,
        data,
        pal,
        pos2(cx2, y + 130.0),
        &MockTray::Range(7.0, 10.0, 4, vec!["Lost Halls", "The Void"], 1),
        false,
    );
    let r1 = mock_reward(painter, &ctx, icons, data, pal, pos2(cxr, y), &[], &[], "+3,000 Fame", true);
    let r2 = mock_reward(painter, &ctx, icons, data, pal, pos2(cxr, y + 130.0), &[], &[], "+5,000 Fame", true);
    let r3 = mock_reward(painter, &ctx, icons, data, pal, pos2(cxr, y + 260.0), &[64911], &[], "+7,500,000 BXP", false);
    let out = |r: egui::Rect, dy: f32| pos2(r.right(), r.center().y + dy);
    // the gaps between the rows
    let ch1 = y + MOCK_TRAY_H + 28.0;
    let mut ls: Vec<MLine> = Vec::new();
    // dashed: C's runs could count for the difficulty
    m_dashed(&mut ls, m_s(pos2(c.right(), c.top() + 14.0), pos2(m.left() - 3.0, m.bottom() - 14.0)), M_BLUE.gamma_multiply(0.8));
    m_arrow(painter, pos2(m.left() - 3.0, m.bottom() - 14.0), M_BLUE.gamma_multiply(0.8));
    // a lane: out of a box, a corner down/up into a gap at `turn_in`, along it, a corner at `turn_out` to the height `to_y`
    // into a reward: several lines side by side flow into one just before it (thicker), one line goes in as it is
    let merge_x = |r: egui::Rect| r.left() - 46.0;
    let w = 2.5;
    // pink: A to 1, alone: straight in
    m_line(&mut ls, vec![out(a, -8.0), m_stop(pos2(r1.left() - 3.0, r1.center().y - 8.0), w)], M_PINK, w);
    m_arrow(painter, pos2(r1.left() - 3.0, r1.center().y - 8.0), M_PINK);
    // green: three lines into 2, corners of 90° only, as few parallel as can be. A and B meet where they reach the upper
    // gap (a brace) and go on as one line; C, alone, joins that line (the one already carrying more is the main one:
    // others join it) by going up before the difficulty; the one line goes down into the reward
    let early = pos2(a.right() + 70.0, ch1);
    let up_x = m.left() - 40.0;
    let joins = pos2(up_x + 18.0, ch1);
    let g1 = m_metro(out(a, 8.0), early, a.right() + 40.0);
    let g2 = m_metro(out(b, -8.0), early, b.right() + 40.0);
    let g3 = m_metro(out(c, 0.0), joins, up_x);
    let two = vec![early, joins];
    let three = m_metro(joins, m_stop(pos2(r2.left() - 3.0, r2.center().y), 4.5), merge_x(r2));
    m_line(&mut ls, g1, M_GREEN, w);
    m_line(&mut ls, g2, M_GREEN, w);
    m_line(&mut ls, g3, M_GREEN, w);
    m_line(&mut ls, two, M_GREEN, 3.5);
    m_line(&mut ls, three, M_GREEN, 4.5);
    m_arrow_w(painter, pos2(r2.left() - 3.0, r2.center().y), M_GREEN, 4.5);
    // blue: B into the difficulty (its row), the difficulty down the lower gap into 3 (alone: as it is); its corners
    // away from the green ones
    let bm = pos2(m.left() - 3.0, m.center().y);
    m_line(&mut ls, vec![out(b, 8.0), m_stop(bm, w)], M_BLUE, w);
    m_arrow(painter, bm, M_BLUE);
    let b3 = pos2(r3.left() - 3.0, r3.center().y);
    m_line(&mut ls, m_metro(out(m, 0.0), m_stop(b3, w), m.right() + 24.0), M_BLUE, w);
    m_arrow(painter, b3, M_BLUE);
    m_draw_lines(painter, &ls);
}

fn m_arrow(painter: &egui::Painter, tip: egui::Pos2, c: egui::Color32) {
    m_arrow_w(painter, tip, c, 2.0);
}

/// An arrowhead for a line `w` wide: long and wide enough to stay pointy around it.
fn m_arrow_w(painter: &egui::Painter, tip: egui::Pos2, c: egui::Color32, w: f32) {
    use egui::pos2;
    let (len, half) = m_head(w);
    painter.add(egui::Shape::convex_polygon(
        vec![tip, pos2(tip.x - len, tip.y - half), pos2(tip.x - len, tip.y + half)],
        c,
        egui::Stroke::NONE,
    ));
}

/// An arrowhead's length and half width for a line `w` wide.
fn m_head(w: f32) -> (f32, f32) {
    (9.0f32.max(w * 2.8), 5.0f32.max(w * 1.6))
}

/// Where a line `w` wide ends before an arrowhead at `tip`: a little inside the head, short of its point.
fn m_stop(tip: egui::Pos2, w: f32) -> egui::Pos2 {
    egui::pos2(tip.x - m_head(w).0 + 3.0, tip.y)
}
