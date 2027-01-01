use super::*;
use iced::{Pixels, Rectangle, Renderer, Size};
#[test]
fn viewport_tracks_startup_and_ignores_minimized_dimensions() {
    let mut app=App::default();
    let _=app.update(Msg::Viewport(Size::new(1234.,780.)));
    let _=app.update(Msg::Viewport(Size::new(0.,0.)));
    assert_eq!((app.window_width,app.window_height),(1234.,780.));
}
#[test]
fn screens() {
    let mut app = App::default();
    app.reference = data::Reference {
        data: serde_json::from_str(include_str!("../assets/starter.json")).unwrap(),
        origin: "Prototype starter records".into(),
        warning: String::new(),
    };
    app.store = store::Store {
        path: "workspace-v1.json".into(),
        native: false,
        blocked: false,
        notice: String::new(),
    };
    app.planner = Planner::default();
    app.error.clear();
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(),
        Pixels(16.),
    ));
    for (w, h) in [(996, 1046), (1440, 900), (900, 660), (1912, 1010), (1748, 900),(1586,992),(410,620),(360,164)] {
        app.backups = Default::default();
        let size = Size::new(w as f32, h as f32);
        let _ = app.update(Msg::WindowWidth(size.width));
        let vp = iced_graphics::Viewport::with_physical_size(Size::new(w, h), 1.);
        for page in 0..99 {
            if page>=90 && !matches!(w,996|1440){continue}
            if w==1586 && page!=60{continue}
            if (w<900)!=matches!(page,77|78|82..=89) || (matches!(page,77|82..=89) && w!=410) || (page==78 && w!=360){continue}
            app.pocket=Default::default();
            app.scenery=Default::default();app.dashboard_customizing=false;
            app.window_height=h as f32;
            if (66..=73).contains(&page) && w!=996 {continue}
            if (64..=76).contains(&page) && !matches!(w,996|1440){continue}
            app.economy.history=false;app.economy.form=None;app.economy.error.clear();
            app.versions=None;
            if w == 996 && !matches!(page,38..=41 | 49..=51 | 53..=55 | 57..=76 | 79..=81 | 90..=98) {continue;}
            if w > 1440 && page != 23 && !matches!(page, 30 | 33 | 34 | 37 | 38 | 40 | 41 | 49 | 51 | 53..=55 | 60..=62 | 79..=81) {
                continue;
            }
            // Each render starts a new scenario. A preceding editor preview
            // must not trigger the unsaved-changes prompt during navigation.
            app.adventures=Default::default();
            app.tasks=Default::default();
            app.achievements=Default::default();
            app.checklist_title=None;
            app.task_note=None;
            app.prefs = None;
            app.backups = Default::default();
            app.store.native = page >= 14;
            app.form = None;
            app.setup = None;
            let screen = page;
            let page = match screen {
                14 | 15 => {
                    app.reference.data["characters"] = serde_json::json!([{"id":"demo","name":"Vaelen Stormcaller","role":"Tank","server":"NA","className":"Arcanist"}]);
                    5
                }
                16..=20 | 22 => 13,
                21 => 5,
                23..=29 => 6,
                30..=37 => 7,
                38 => 2,
                39 => 3,
                40..=42 => 4,
                43 => 0,
                44..=46 => 13,
                47 => 0,
                48 => 13,
                49 => 14,
                50 | 57 => 1,
                51 => 11,
                52 => 16,
                53 => 17,
                54 | 63 => 15,
                55 => 0,
                56 => 11,
                58 | 59 => 10,
                60..=62 => 0,
                64=>6,65=>11,66..=73=>17,74..=89=>0,90|91=>16,92..=97=>18,98=>13,
                _ => screen,
            };
            if screen == 15 {
                let _ = app.update(Msg::Edit(Some("demo".into())));
            }
            app.journal = Default::default();
            let _ = app.update(Msg::Page(page));
            if matches!(screen,49|51|53..=55|92..=97) {assert_eq!(app.page,page);}
            if (17..=20).contains(&screen) || screen == 22 {
                if screen == 22 {
                    app.store.native = false;
                }
                let _ = app.update(Msg::Setup(setup::Action::Open));
                app.setup.as_mut().unwrap().step = if screen == 22 { 0 } else { screen - 17 };
            }
            if screen == 21 {
                let _ = app.update(Msg::RemoveCharacter("demo".into()));
            }
            if (23..=29).contains(&screen) {
                use companions::Action::*;
                app.reference.data = demo_party();
                app.companions = companions::State::load(&app.reference.data);
                if screen != 23 {
                    let _ = app.update(Msg::Companion(Open(4)));
                }
                let action = match screen {
                    25 => Some(Build(Some(0))),
                    26 => Some(Compare(Some(0))),
                    27 => Some(Identity(false)),
                    28 => Some(Ask(Some(0))),
                    29 => Some(History(0)),
                    _ => None,
                };
                if let Some(act) = action {
                    let _ = app.update(Msg::Companion(act));
                }
            }
            if (30..=37).contains(&screen) {
                use player::Action::*;
                app.reference.data = demo_builds();
                app.player = Default::default();
                if screen > 30 {
                    let id = "ice".to_string();
                    let _ = app.update(Msg::Player(match screen {
                        31 => View(id),
                        37 => Ask(id),
                        _ => Edit(id),
                    }));
                    if (32..=36).contains(&screen) {
                        let _ = app.update(Msg::Player(Tab(screen - 32)));
                    }
                }
            }
            if screen >= 38 {
                app.reference.data = demo_tasks();
                app.tasks = Default::default();
                if screen == 41 {
                    app.tasks.draft =
                        Some(crate::tasks::draft(app.reference.data["items"][2].clone()).unwrap())
                }
                if screen == 42 {
                    app.tasks.archive = true
                }
                if screen == 44 {
                    app.tasks.reset = Some(0)
                }
            }
            if screen >= 47 {
                app.reference.data["settings"]["showBottomNavigation"] = serde_json::json!(true);
                app.reference.data["settings"]["nativeWidgetOrder"] = serde_json::json!([
                    "character",
                    "daily_reset",
                    "daily_summary",
                    "weekly_summary"
                ]);
                if screen == 48 {
                    let _ = app.update(Msg::Pref(appearance::Action::Edit));
                }
            }
            if screen == 46 {
                let _ = app.update(Msg::Backup(backup::Action::Reset));
            }
            if matches!(screen,49|51|53..=55) {
                use serde_json::json;
                let party=demo_party();
                let data=&mut app.reference.data;
                data["companions"]=party["companions"].clone();
                data["companions"][4]["favorite"]=json!(true);
                data["companionTests"]=json!([{
                    "id":"preview","companionId":"comp_sharp","buildId":"b4",
                    "companionBuildSnapshot":{"name":"Ice Staff Tank","role":"Tank"},
                    "target":"Sharpfang","title":"Sharpfang","date":"2026-12-29",
                    "measurements":{"damageDuration":450,"deaths":0,"lowestHealth":36,"lostAggro":0},
                    "testTypes":["Companion tactics"]
                }]);
                if screen==53 && w==996 {
                    data["companionTests"][0]["title"]=json!("Black Rose Prison");
                    data["companionTests"][0]["target"]=json!("Black Rose Prison");
                    data["companionTests"][0]["measurements"]=json!({"deaths":3,"lowestHealth":0,"lostAggro":7,"emergencyHeals":5});
                }
                app.companions=companions::State::load(data);
                app.companions.featured="comp_sharp".into();
                app.journal=Default::default();
                if screen==54 {
                    app.journal.comp=true;
                    app.journal.step=match w { 900=>1, 1440=>2, 1748=>4, _=>3 };
                    app.journal.draft=data["companionTests"][0].clone();
                    app.journal.draft["testTypes"]=json!(["Companion tactics","Support / Utility"]);
                    app.journal.draft["measurements"]=json!({
                        "selfBuffs":"Sleetmail · 20% damage reduction",
                        "playerBuffs":"Sleetmail · Major Resolve"
                    });
                    app.journal.timer.change(session::Control::Start);
                }
            }
            if screen==49 {
                let mut b=routines::board(&app.reference.data).unwrap();
                for (i,card) in b.iter_mut().enumerate(){card.expanded=i==0;}
                app.reference.data["companionDailies"]=serde_json::json!(b);
            }
            if screen==50 || screen==57 {
                app.path=Some("render-only".into());
                app.planner.tasks=vec![Entry{title:"Complete Telvanni Dailies".into(),expanded:true,steps:vec![data::Step{title:"Complete Delve Daily".into(),..Default::default()},data::Step{title:"Complete Bastian Nymic".into(),..Default::default()}],..Default::default()}];
            }
            if matches!(screen,58|59) {
                app.achievements=Default::default();
                app.reference.data["achievements"]=serde_json::json!([{
                    "id":"test-tracker","title":"Explore Vvardenfell","type":"Achievement",
                    "priority":"Normal","scope":"account","category":"General","target":3,"current":1,
                    "checklist":[{"title":"Discover Vivec City","completed":true},{"title":"Visit Ald’ruhn","completed":false}]
                }]);
                if screen==59 {let _=app.update(Msg::Achievement(achievements::Action::Edit(Some(0))));}
            }
            if screen==57 {let _=app.update(Msg::RenameTask(0));}
            if screen==51 {
                app.tasks.managing_gold=matches!(w,996|1440);
                app.tasks.archived_gold=w==1440;
                app.reference.data["items"][3]["archived"]=serde_json::json!(w==1440);
                app.reference.data["items"][3]["target"]=serde_json::json!(1500000);
                app.economy.chart_income=false;
                app.reference.data["startingBalances"]=serde_json::json!({"carried":0,"bank":1153000});
                app.reference.data["transactions"]=serde_json::json!([
                    {"id":"inc","date":"2026-12-29T10:00:00Z","kind":"income","category":"Loot & Rewards","amount":187636},
                    {"id":"a","date":"2026-12-29T12:00:00Z","kind":"expense","category":"Repairs","amount":2896},
                    {"id":"b","date":"2026-12-29T13:00:00Z","kind":"expense","category":"Outfit Station","amount":9750},
                    {"id":"c","date":"2026-12-29T14:00:00Z","kind":"expense","category":"Gear","amount":13000},
                    {"id":"d","date":"2026-12-29T15:00:00Z","kind":"expense","category":"Wayshrine Travel","amount":3250}
                ]);
            }
            if screen==55 {
                if w==996 {
                    app.reference.data["settings"]["nativeWidgets"]=serde_json::json!({
                        "pinned_weekly":false,"pinned_goals":true,"pinned_daily":true,"pinned_companion":true,
                        "daily_reset":false,"weekly_reset":false,"economy":false
                    });
                }
                app.planner.tasks=vec![Entry{title:"Overdue".into(),due:"2000-01-01 00:00".into(),..Default::default()}];
                assert_eq!(app.overdue_count(),1);
                let mut cards=routines::board(&app.reference.data).unwrap();
                cards[0].pins.insert(0);
                app.reference.data["companionDailies"]=serde_json::json!(cards);
            }
            if screen==56 {
                app.economy.chart_income=true;
                app.reference.data["transactions"]=serde_json::json!([{"kind":"income","category":"Loot","amount":1200}]);
            }
            if (60..=62).contains(&screen) {
                use serde_json::json;
                app.play=Default::default();
                app.play.open=true;
                app.play.plan_expanded=screen==60 && matches!(w,1748|1586);
                app.reference.data["characters"]=json!([{"id":"a","name":"Dabs-the-Rosin"}]);
                app.reference.data["companions"]=json!([{"id":"c","name":"Sharp-as-Night","builds":[{"id":"b","name":"Ice Staff Tank"}]}]);
                let mut p:session::Plan=serde_json::from_value(json!({
                    "name":"A morning in Blackwood","zone":"Blackwood","character":"a","companion":"c","build":"b","selected":1,
                    "steps":[{"title":"Crafting writs","kind":"Daily","done":true},
                    {"title":"Defeat Sharpfang","kind":"Companion test","instructions":"Let Sharp fight solo. Record any emergency heals."},
                    {"title":"Complete a delve","kind":"Companion daily"}]
                })).unwrap();
                if screen==61 {app.play.expanded=Some(1);app.play.draft=Some(p.clone())}
                if screen==60 {p.notes="Sharp held aggro through the first heavy attack. I stayed out of range and watched how he handled reinforcements without any emergency heals.\nNext run, try the same encounter with a different skill.".into()}
                if screen==62 {
                    p.seconds=1725;p.result=Some([17500,3250]);p.steps[1].done=true;p.steps[1].report="sharp".into();p.steps[2].skipped=true;
                    p.notes="Sharp held aggro the entire fight.".into();
                    app.reference.data["companionTests"]=json!([{"id":"sharp","measurements":{"damageDuration":450,"lowestHealth":36,"deaths":0,"lostAggro":0}}]);
                    app.reference.data["playSessions"]=json!({"history":[p]});
                    app.play.recap=Some(0);
                }else{app.reference.data["playSessions"]=json!({"active":p})}
            }
            if (79..=81).contains(&screen){
                use serde_json::json;
                app.play=Default::default();
                app.play.open=true;
                app.reference.data=demo_tasks();
                app.reference.data["companions"]=demo_party()["companions"].clone();
                app.reference.data["playSessions"]=json!({"history":[{"name":"A morning in Blackwood","zone":"Blackwood","companion":"comp_sharp","build":"b4","seconds":2240,"finished":"2026-12-30T13:00:00Z","steps":[{"kind":"Companion test","title":"Sharpfang","done":true},{"kind":"Custom","title":"Explore"}]}]});
                if screen>79{app.play.draft=Some(Default::default());app.play.picking=screen==81}
                if screen==80 && w==996 {
                    let mut plan=session::starters().remove(0);
                    plan.zone="Jerall Pass".into();
                    app.play.draft=Some(plan);
                    app.play.expanded=Some(0);
                }
            }
            if screen == 63 {
                use serde_json::json;
                app.reference.data["companions"]=json!([
                    {"name":"Sharp-as-Night","id":"comp_sharp"},
                    {"name":"Tanlorin","id":"comp_tanlorin"}
                ]);
                app.reference.data["companionTests"]=json!([
                    {"target":"Sharpfang","companionId":"comp_sharp","date":"2026-12-28","companionBuildSnapshot":{"name":"Ice Staff Tank"},"measurements":{"damageDuration":450,"lowestHealth":36}},
                    {"target":"Sharpfang","companionId":"comp_sharp","date":"2026-12-29","companionBuildSnapshot":{"name":"Ice Staff Tank"},"measurements":{"damageDuration":570,"lowestHealth":60}},
                    {"target":"Sharpfang","companionId":"comp_tanlorin","date":"2026-12-28","companionBuildSnapshot":{"name":"Hybrid Tank"},"measurements":{"damageDuration":420,"lowestHealth":67}}
                ]);
                let _ = app.update(Msg::Journal(journal::Action::Analytics(Some(Default::default()))));
                assert!(app.journal.analytics.is_some());
            }
            if screen==64 {
                app.reference.data=history_demo();
                let _=app.update(Msg::Version(versions::Action::Open(versions::Key::new("comp_sharp","b4"))));
                assert!(app.versions.is_some());
            }
            if screen==65 {
                use serde_json::json;
                app.reference.data["startingBalances"]=json!({"carried":76500,"bank":250000});
                app.reference.data["transactions"]=json!([
                    {"date":"2026-11-20","kind":"expense","amount":20500,"category":"Gear"},
                    {"date":"2026-12-03","kind":"income","amount":40000},
                    {"date":"2026-12-06","kind":"expense","amount":14500,"category":"Crafting Materials"},
                    {"date":"2026-12-13","kind":"income","amount":26500},
                    {"date":"2026-12-18","kind":"expense","amount":12500,"category":"Gear"},
                    {"date":"2026-12-25","kind":"income","amount":12000}
                ]);
                app.economy.history=true;
                app.economy.month=chrono::NaiveDate::from_ymd_opt(2026,12,1);
                app.economy.day=Some(17);
            }
            if (66..=73).contains(&screen) {
                use serde_json::json;
                let mut data=demo_party();
                let j=screen-66;
                let c=&mut data["companions"][j];
                c["level"]=json!("20");
                c["rapport"]=json!("Companion");
                c["className"]=json!(["Dragonknight","Nightblade","Sorcerer","Templar","Warden","Arcanist","Soul Mage/Dragon Knight","Necromancer"][j]);
                c["activeBuildId"]=json!("overlay");
                c["builds"]=json!([{"id":"overlay","name":if j==6 {"Dual-Wield"}else{"Sword + Shield"},
                    "role":if j==6 {"Support DPS"}else{"Tank"},"weapon":"Sword","weapon2":if j==6 {"Sword"}else{"Shield"}}]);
                app.companions=companions::State::load(&data);
                app.companions.featured=journal::val(&data["companions"][j]["id"]);
                app.reference.data=data;
            }
            if matches!(screen,74..=78|82..=89){
                use serde_json::json;
                app.play=Default::default();
                app.store.native=true;
                app.dashboard_customizing=screen==75;
                app.reference.data=demo_party();
                let d=&mut app.reference.data;
                d["settings"]["freeDashboard"]=json!(true);
                d["settings"]["dashboardArt"]=json!({"glass":true,"art":{"default":{"kind":"blackwood"}}});
                d["startingBalances"]=json!({"carried":42500,"bank":700000});
                d["items"]=json!([{"id":"a","title":"Crafting writs","type":"daily","pinned":true},{"id":"b","title":"Complete a delve","type":"daily","pinned":true}]);
                d["playSessions"]=json!({"active":{"name":"A morning in Blackwood","steps":[{"kind":"Daily","title":"Writs","done":true},{"kind":"Companion test","title":"Sharpfang"}]}});
                if screen>=77{
                    app.pocket.full=Some(Size::new(1440.,900.));
                    app.pocket.folded=screen==78;
                    app.pocket.draft=None;
                    d["settings"]["compactLayout"]=json!(0);
                    let p=&mut d["playSessions"]["active"];
                    p["selected"]=json!(1);p["companion"]=json!("comp_sharp");p["build"]=json!("b4");
                    p["steps"].as_array_mut().unwrap().push(json!({"title":"Finish a delve","kind":"Custom"}));
                    app.play.fight=Some(Default::default());
                    app.play.fight.as_mut().unwrap().change(session::Control::Start);
                }
                if screen>=82{
                    d["playSessions"]=json!({});
                    app.play=Default::default();
                    app.path=Some("render-only".into());
                    app.planner.tasks=vec![Entry{title:"Telvanni dailies".into(),steps:vec![data::Step{title:"Complete a delve".into(),..Default::default()}],..Default::default()},
                        Entry{title:"Collect daily rewards".into(),done:true,..Default::default()}];
                    if screen==82 || screen>=88{d["settings"]["compactLayout"]=json!(4)}
                    if screen==83{app.pocket.draft=Some(pocket::Layout::preset(0))}
                    if (85..=87).contains(&screen){d["settings"]["compactLayout"]=json!(2)}
                    if screen==89{app.pocket.completed[5]=true}
                    if screen==84{
                        d["settings"]["compactLayout"]=json!(1);
                        let mut l=pocket::Layout::preset(1);l.glass=true;
                        d["settings"]["compactLayouts"]=json!({"1":l});
                    }
                }
                if screen==76{
                    app.scenery.editor=Some(d["settings"]["dashboardArt"].clone());
                    app.scenery.scope="default".into();
                    app.scenery.widget="daily_reset".into();
                }
            }
            if screen==86 || screen==87{
                use economy::Action::*;
                let _=app.update(Msg::Economy(Start("transfer")));
                let _=app.update(Msg::Economy(Field("amount","1500".into())));
                if screen==87{let _=app.update(Msg::Economy(Review));}
            }
            if screen==88{let _=app.update(Msg::RenameTask(0));}
            if screen==90 || screen==91 {
                use serde_json::json;
                app.reference.data["characters"]=json!([{"id":"hero","name":"Dabs-the-Rosin","className":"Warden","server":"NA",
                    "playerBanner":{"bannerMode":"Illustration","race":"Argonian","look":"Female"}}]);
                app.reference.data["playerBuilds"]=json!([{"id":"mage","characterId":"hero","name":"Frost Mage",
                    "weapons":[{"type":"Frost Staff"}],"armor":[{"weight":"Light"}]}]);
                if screen==91{
                    use player_art::Action::*;
                    for a in [Edit("hero".into()),Set("weapon","Bow".into()),Set("armor","Medium".into())]{
                        app.player_art_update(a).unwrap();
                    }
                }
            }
            if (92..=97).contains(&screen){
                use serde_json::json;
                app.reference.data["adventures"]=json!([
                    {"id":"first","title":"A morning with Sharp","date":"2026-12-31","location":"Blackwood",
                        "characterName":"Dabs-the-Rosin","companionName":"Sharp-as-Night","category":"Adventures with Sharp",
                        "session":"2026-12-31T16:00:00Z","seconds":1725,"gold":[17500,3250],"photos":[],
                        "activities":[{"title":"Crafting writs","done":true},{"title":"Sharpfang","companion":true,"report":"sharp","done":true},{"title":"Complete a delve","skipped":true}],
                        "notes":"Sharp held his ground through both heavy attacks. I kept my staff lowered and let him finish the fight."},
                    {"id":"second","title":"Into Blackrose Prison","date":"2026-12-29","location":"Murkmire","category":"Arena runs","notes":"A close finish.","photos":[]},
                    {"id":"third","title":"Following the river","date":"2026-12-23","location":"Shadowfen","category":"Adventures with Sharp","photos":[]}
                ]);
                app.reference.data["playSessions"]=json!({"history":[{"finished":"2026-12-31T16:00:00Z"}]});
                app.reference.data["companionTests"]=json!([{"id":"sharp"}]);
                app.adventures.month=chrono::NaiveDate::from_ymd_opt(2026,12,1);
                if screen<=95{app.adventures.tab=screen-92}
                else{
                    let _=app.update(Msg::Adventure(adventures::Action::Open("first".into())));
                    if screen==97{let _=app.update(Msg::Adventure(adventures::Action::Edit));}
                }
            }
            if screen==98{
                app.finder.group=Some(9);
                for (kind,title) in [("history","Testing with Sharp"),("items","Review gear and skills"),("adventures","A morning with Sharp")]{
                    recovery::keep(&mut app.reference.data,kind,0,serde_json::json!({"title":title})).unwrap();
                }
            }
            let mut ui = iced_runtime::UserInterface::build(
                app.view(),
                size,
                Default::default(),
                &mut renderer,
            );
            ui.draw(
                &mut renderer,
                &ui::theme(),
                &iced_core::renderer::Style {
                    text_color: iced::color!(0xebe4d1),
                },
                iced_core::mouse::Cursor::Unavailable,
            );
            if let Renderer::Secondary(r) = &mut renderer {
                let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
                r.draw::<String>(
                    &mut pm.as_mut(),
                    &mut tiny_skia::Mask::new(w, h).unwrap(),
                    &vp,
                    &[Rectangle::with_size(size)],
                    iced::color!(0x121510),
                    &[],
                );
                if screen==74 && w==1440{
                    // The bottom-right session panel must contain light foreground
                    // text even when blur is drawn through a separate clip layer.
                    let ink=pm.data().chunks_exact(4).enumerate().filter(|(i,p)|{
                        let x=i%1440;let y=i/1440;
                        (1116..1380).contains(&x) && (625..750).contains(&y) && p[0].min(p[1]).min(p[2])>162
                    }).count();
                    assert!(ink>50,"Glass obscured the session controls ({ink} light pixels)");
                }
                assert!(pm.data().chunks_exact(4).any(|p| p[0] > 150));
                if (screen >= 38 || matches!(screen, 22 | 23 | 29 | 31))
                    && std::env::var_os("ESO_PREVIEW_PNG").is_some()
                {
                    for pixel in pm.data_mut().chunks_exact_mut(4) {
                        pixel.swap(0, 2);
                    }
                    // Keep the companion report comparison in the session/report preview bundle.
                    let preview=match screen {
                        92..=98=>format!("55-adventure-{screen}"),90|91=>format!("55-player-{screen}"),63=>"62-analytics".into(),64=>"62-versions".into(),65=>"51-history".into(),
                        79..=81=>format!("60-session-{screen}"),74..=78|82..=89=>format!("55-design-{screen}"),66..=73=>format!("53-companion-{}",screen-65),_=>screen.to_string(),
                    };
                    pm.save_png(format!("target/screen-{preview}-{w}.png"))
                        .unwrap()
                }
            }
        }
    }
}
#[test]
fn dashboard_layouts_cover_every_palette_and_text_scale() {
    let mut app = App::default();
    app.setup = None;
    app.store.native = true;
    app.reference.data = setup::fresh();
    app.reference.data["companions"][4]["favorite"] = serde_json::json!(true);
    app.companions.featured = "comp_sharp".into();
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(), Pixels(16.),
    ));
    for scheme in &appearance::SCHEMES {
        let theme = scheme.theme();
        for (width, compact, percent) in [(900., true, 125), (1440., false, 100)] {
            let settings = &mut app.reference.data["settings"];
            settings["nativeTheme"] = serde_json::json!(scheme.name);
            settings["nativeCompact"] = serde_json::json!(compact);
            settings["uiText"] = serde_json::json!(percent);
            app.window_width = width;
            assert_eq!(app.scheme().name, scheme.name);
            for page in [0, 9, 10, 11, 13, 17, 17] {
                if page == 17 {
                    let c = &mut app.reference.data["companions"][4];
                    let weapon = if companions::current_weapon(c) == "Ice Staff" { "Restoration Staff" } else { "Ice Staff" };
                    c["activeBuildId"] = serde_json::json!("kit");
                    c["builds"] = serde_json::json!([{"id":"kit","name":"Murkmire","weapon":weapon}]);
                    assert!(app.companions.banners.get(c).is_some());
                }
                app.page = page;
                let mut layout = iced_runtime::UserInterface::build(
                    app.view(), Size::new(width, 800.), Default::default(), &mut renderer,
                );
                let _ = layout.draw(&mut renderer, &theme,
                    &iced_core::renderer::Style { text_color: scheme.ink },
                    iced_core::mouse::Cursor::Unavailable);
            }
        }
    }
}

#[test]
fn checklist_actions() {
    let folder = crate::test_support::temp_dir("command-ui");
    let path = folder.join("local.json");
    let mut a = App {
        planner: Planner::default(),
        path: Some(path.clone()),
        ..App::default()
    };
    for m in [
        Msg::Page(1),
        Msg::Draft("  Gear  ".into()),
        Msg::Add,
        Msg::Check(0, true),
        Msg::Remove(Some(0)),
        Msg::Remove(None),
        Msg::Delete,
    ] {
        let _ = a.update(m);
    }
    let saved = Planner::load(&path).unwrap();
    assert_eq!(
        saved.tasks,
        vec![Entry {
            title: "Gear".into(),
            done: true,
            ..Entry::default()
        }]
    );
    crate::sounds::take();
    let _ = a.update(Msg::Check(0, false));
    assert_eq!(crate::sounds::take(), [crate::sounds::Cue::Undo]);
    use checklist::Action as C;
    for m in [Msg::RenameTask(0), Msg::TaskTitle("Unsaved".into()), Msg::Personal(0,C::Add), Msg::CancelTaskTitle] {let _=a.update(m);}
    assert_eq!(a.planner.tasks[0].title,"Gear");
    assert!(Planner::load(&path).unwrap().tasks[0].steps.is_empty());
    for m in [Msg::RenameTask(0),Msg::TaskTitle("Saved".into()),Msg::SaveTaskTitle] {let _=a.update(m);}
    assert_eq!(Planner::load(&path).unwrap().tasks[0].title,"Saved");
    for action in [C::Expand,C::Add,C::Title(0,"Steps".into()),C::Add,C::Move(0,1),
        C::Check(1,true),C::Delete(0),C::Due("2001-01-01 09:00".into())] {
        let _=a.update(Msg::Personal(0,action));
    }
    a.check_due();
    assert!(crate::sounds::take().is_empty());
    let saved=Planner::load(&path).unwrap();
    assert!(saved.tasks[0].done && saved.tasks[0].expanded);
    assert_eq!(saved.tasks[0].steps[0].title,"Steps");
    let _=a.update(Msg::Check(0,false));
    crate::sounds::take();
    a.check_due();
    a.planner=Planner::load(&path).unwrap();
    a.check_due();
    assert_eq!(crate::sounds::take(),[crate::sounds::Cue::Reminder]);
    let _ = a.update(Msg::Remove(Some(0)));
    let _ = a.update(Msg::Delete);
    let deleted=Planner::load(&path).unwrap();
    assert!(deleted.tasks.is_empty());
    assert_eq!(deleted.deleted[0].2.steps[0].title,"Steps");
    a.store.native=true;a.store.blocked=false;a.page=13;
    a.recover_row(recovery::Action::Select(deleted.deleted[0].0.clone(),false)).unwrap();
    a.recover_row(recovery::Action::Confirm).unwrap();
    assert_eq!(Planner::load(&path).unwrap().tasks[0],deleted.deleted[0].2);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(folder.join("workspace.lock")).unwrap();
    std::fs::remove_dir(folder).unwrap();
}

fn isolated(name: &str) -> (App, PathBuf) {
    let folder = crate::test_support::temp_dir(&format!("eso-{name}"));
    let mut app = App::default();
    app.reference = data::Reference {
        data: serde_json::from_str(include_str!("../assets/starter.json")).unwrap(),
        origin: "Prototype starter records".into(),
        warning: String::new(),
    };
    app.store = store::Store::open(folder.join("workspace-v1.json"), &mut app.reference);
    app.setup = Some(setup::Setup::initial());
    (app, folder)
}
#[test]
fn wizard_skip_resume_finish() {
    use setup::Action::*;
    let (mut a, dir) = isolated("wizard");
    assert!(a.store.needs_setup());
    a.setup_action(Close).unwrap();
    assert!(!a.store.needs_setup());
    assert!(!a.store.path.exists());
    for m in [
        Open,
        Next,
        Set(0, "EU".into()),
        Set(1, "UTC".into()),
        Set(2, "22:00".into()),
        Toggle(1, false),
        Next,
        Set(5, "One".into()),
        Add,
        Set(5, "Two".into()),
        Next,
        Back,
        Next,
        Finish,
    ] {
        a.setup_action(m).unwrap()
    }
    let d = &a.reference.data;
    assert_eq!(d["characters"].as_array().unwrap().len(), 2);
    assert_eq!(d["characters"][1]["server"], "EU");
    assert_eq!(d["settings"]["timeZone"], "UTC");
    assert_eq!(d["settings"]["dailyResetHourUTC"], 22);
    assert_eq!(d["soundEnabled"], false);
    assert_eq!(d["items"], serde_json::json!([]));
    assert_eq!(d["companions"].as_array().unwrap().len(), 8);
    assert!(a.store.native);
    let bytes = std::fs::read(&a.store.path).unwrap();
    for m in [Open, Next, Set(0, "NA".into()), Close] {
        a.setup_action(m).unwrap()
    }
    assert_eq!(bytes, std::fs::read(&a.store.path).unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn phase_two_upgrade_delete_and_recover() {
    use serde_json::json;
    let (mut a, dir) = isolated("upgrade");
    let old = json!({"schemaVersion":1,"settings":{"server":"NA","other":72},"characters":[{"id":"c","name":"Test"},{"id":"keep","name":"Other"}],"items":[{"characterId":"c"},{"characterId":"keep"}],"research":[{"characterId":"c"}],"playerBuilds":[{"id":"b","characterId":"c"},{"id":"q","characterId":"keep"}],"playerTests":[{"playerBuildSnapshot":{"id":"b"},"attachments":[{"name":"test.png"}]},{"buildId":"b"},{"playerBuildId":"q"}],"activePlayerBuildId":"b","companionTests":[{"playerBuildId":"b","playerBuildSnapshot":{"id":"b"},"notes":"keep"}]});
    std::fs::write(&a.store.path, old.to_string()).unwrap();
    a.store = store::Store::open(a.store.path.clone(), &mut a.reference);
    assert!(a.store.native && !a.store.needs_setup());
    a.setup = None;
    use setup::Action::*;
    for action in [
        Open,
        Next,
        Set(1, "America/Denver".into()),
        Next,
        Next,
        Finish,
    ] {
        a.setup_action(action).unwrap()
    }
    let base = a.reference.data.clone();
    assert_eq!(base["settings"]["other"], 72);
    assert_eq!(base["characters"], old["characters"]);
    let _ = a.update(Msg::RemoveCharacter("c".into()));
    let _ = a.update(Msg::CancelRemoval);
    assert_eq!(a.reference.data, base);
    let _ = a.update(Msg::RemoveCharacter("c".into()));
    let _ = a.update(Msg::ConfirmRemoval);
    let d = &a.reference.data;
    assert_eq!(d["characters"], json!([old["characters"][1]]));
    assert_eq!(d["items"], json!([{"characterId":"keep"}]));
    assert_eq!(d["playerTests"], json!([{"playerBuildId":"q"}]));
    assert_eq!(d["research"], json!([]));
    assert_eq!(d["companionTests"][0]["notes"], "keep");
    assert_eq!(d["companionTests"][0]["playerBuildId"], "");
    assert_eq!(d["activePlayerBuildId"], "");
    a.store.restore(&mut a.reference).unwrap();
    assert_eq!(a.reference.data, base);
    std::fs::remove_dir_all(dir).unwrap();
}

fn demo_party() -> serde_json::Value {
    use serde_json::json;
    let mut data: serde_json::Value =
        serde_json::from_str(include_str!("../assets/starter.json")).unwrap();
    for (i, r, w, n) in [
        (0, "DPS", "Inferno Staff", "Ember path"),
        (1, "Healer", "Restoration Staff", "Twilight healer"),
        (4, "Tank", "Ice Staff", "Ice Staff Tank"),
        (5, "Support DPS", "Ice Staff", "Frost support"),
    ] {
        let c = &mut data["companions"][i];
        c["className"] = json!(["Dragonknight", "Nightblade", "", "", "Warden", "Arcanist"][i]);
        c["weapon"] = json!(w);
        c["level"] = json!("20");
        c["questProgress"] = json!("Completed");
        c["rapport"] = json!("Allied");
        c["role"] = json!(r);
        c["activeBuildId"] = json!(format!("b{i}"));
        c["builds"] = json!([{"name":n,"role":r,"id":format!("b{i}"),"weapon":w,"status":"Tested","weaponTrait":"Quickened","weaponQuality":"Legendary","armor":[{"slot":"Head","weight":"Heavy","trait":"Bolstered","quality":"Epic","unknown":42}],"skills":["Shield","","","","","Storm"]}]);
    }
    data["companionTests"] = json!([{"companionId":"comp_sharp","buildId":"b4","title":"Survival trial","date":"2026-12-18","target":"Training session","measurements":{"duration":{"value":60,"unit":"s"}},"attachments":[{"name":"test.txt"}]},{"companionId":"comp_mirri","buildId":"b1","title":"Other test"}]);
    data
}
#[test]
fn companion_lifecycle() {
    use companions::Action::*;
    let (mut a, dir) = isolated("companion");
    a.setup = None;
    a.store.start(&mut a.reference, demo_party()).unwrap();
    let _ = a.update(Msg::Page(6));
    let act = |app: &mut App, m| {
        let _ = app.update(Msg::Companion(m));
    };
    for m in [
        Open(4),
        Identity(false),
        Field("notes".into(), "Updated".into()),
        Save,
        Build(Some(0)),
        Field("/armor/9/quality".into(), "Legendary".into()),
        Field("/armor/9/trait".into(), "Vigorous".into()),
        Field("/skills/5".into(), "Frost".into()),
        Field("weapon".into(), "Dagger".into()),
        Field("weapon2".into(), "Mace".into()),
        Field("weapon2Quality".into(), "Epic".into()),
        Save,
        Duplicate(0),
        Activate(1),
        Shift(1, 0),
        Shift(0, 1),
        Compare(Some(1)),
        Pick(1, 0),
        Cancel,
        Ask(Some(0)),
        Cancel,
    ] {
        act(&mut a, m)
    }
    let v = &a.reference.data;
    let c = &v["companions"][4];
    let b = &c["builds"][1];
    assert_eq!(c["notes"], "Updated");
    assert_eq!(c["activeBuildId"], b["id"]);
    assert_ne!(b["id"], "b4");
    assert_eq!(b["status"], "Experimental");
    assert_eq!(b["skills"][5], "Frost");
    assert_eq!(companions::current_weapon(c), "Dagger + Mace");
    assert_eq!(b["weapon2Quality"], "Epic");
    assert_eq!(b["armor"][0]["unknown"], 42);
    assert_eq!(b["armor"][9]["quality"], "Legendary");
    assert_eq!(v["companionTests"], demo_party()["companionTests"]);
    let before = v.clone();
    act(&mut a, Ask(Some(0)));
    act(&mut a, Confirm);
    assert_eq!(a.reference.rows("companionTests").len(), 1);
    assert_eq!(
        a.reference.rows("companionTests")[0]["companionId"],
        "comp_mirri"
    );
    a.store.restore(&mut a.reference).unwrap();
    assert_eq!(a.reference.data, before);
    let loaded = store::Store::open(a.store.path.clone(), &mut a.reference);
    assert!(loaded.native);
    assert_eq!(a.reference.data, before);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn remembered_filters_pins_and_research() {
    use tasks::Action::*;
    let (mut a, dir) = isolated("filters153");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    for m in [
        Msg::Page(2),
        Msg::Tracker(Status("Open".into())),
        Msg::Tracker(Search("writ".into())),
        Msg::Tracker(Character("a".into())),
        Msg::Page(3),
        Msg::Tracker(Status("Pinned".into())),
        Msg::Page(4),
        Msg::Tracker(Pin("g".into())),
        Msg::Tracker(Archive(true)),
        Msg::Page(0),
        Msg::PinnedView(2, true),
        Msg::Page(2),
    ] {
        let _ = a.update(m);
    }
    assert_eq!(a.tasks.status, "Open");
    assert_eq!(a.tasks.q, "writ");
    assert_eq!(a.tasks.who, "a");
    assert_eq!(a.pinned_done, [false, false, true, false]);
    assert_eq!(a.reference.data["items"][2]["pinned"], true);
    let _ = a.update(Msg::Page(3));
    assert_eq!(a.tasks.status, "Pinned");
    assert!(a.tasks.q.is_empty());
    let _ = a.update(Msg::Page(4));
    assert!(a.tasks.archive);
    let _ = a.update(Msg::Page(9));
    for b in [true, false] {
        let _ = a.update(Msg::Craft(crafting::Action::AutoRemove(b)));
        assert_eq!(a.reference.data["settings"]["nativeAutoRemoveResearch"], b);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn drag_drop_keepsake_and_cancel() {
    use companions::Action::*;
    let (mut a, dir) = isolated("drag153");
    a.setup = None;
    let before = demo_party();
    a.store.start(&mut a.reference, before.clone()).unwrap();
    for m in [
        Msg::Page(6),
        Msg::CompStart(0),
        Msg::CompEnter(3),
        Msg::CompEnd(None),
    ] {
        let _ = a.update(m);
    }
    assert_eq!(before["companions"], a.reference.data["companions"]);
    for m in [
        Msg::CompStart(0),
        Msg::CompEnter(3),
        Msg::CompEnd(Some(3)),
        Msg::Companion(Open(3)),
        Msg::Companion(Identity(false)),
        Msg::Companion(Field("keepsake".into(), "Unlocked".into())),
        Msg::Companion(Save),
    ] {
        let _ = a.update(m);
    }
    let after = &a.reference.data["companions"];
    assert_eq!(after[0], before["companions"][1]);
    assert_eq!(after[3]["id"], before["companions"][0]["id"]);
    assert_eq!(after[3]["keepsake"], "Unlocked");
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn roster_changes() {
    use companions::Action::*;
    let (mut a, dir) = isolated("roster");
    a.setup = None;
    a.store.start(&mut a.reference, demo_party()).unwrap();
    let _ = a.update(Msg::Page(6));
    for act in [
        Favorites(true),
        Filter(1, "Tank".into()),
        Filter(0, "ice".into()),
    ] {
        let _ = a.update(Msg::Companion(act));
    }
    assert_eq!(a.companions.filtered(&a.reference.data), vec![4]);
    for act in [
        Identity(true),
        Field("name".into(), "New member".into()),
        Save,
        Favorite(8),
        Roster,
        Move(8, 7),
        Open(7),
        Build(None),
        Field("name".into(), "First build".into()),
        Save,
    ] {
        let _ = a.update(Msg::Companion(act));
    }
    let c = &a.reference.data["companions"][7];
    assert_eq!(c["favorite"], true);
    assert_eq!(companions::active(c)["name"], "First build");
    for act in [Ask(None), Confirm] {
        let _ = a.update(Msg::Companion(act));
    }
    assert_eq!(a.reference.rows("companions").len(), 8);
    std::fs::remove_dir_all(dir).unwrap();
}

fn demo_builds() -> serde_json::Value {
    use serde_json::json;
    json!({"schemaVersion":1,"items":[],"settings":{"timeZone":"America/New_York"},"characters":[{"id":"a","name":"Vaelen Stormcaller","className":"Warden","server":"NA","activeBuildId":"ice"},{"id":"b","name":"Lysa","server":"EU","activeBuildId":"bow"}],
"playerBuilds":[
{"id":"ice","name":"Winter’s Watch","className":"Warden","role":"Tank","characterId":"a","status":"Finalized","armor":[{"slot":"Head","weight":"Heavy","set":"Iceheart","quality":"Legendary","enchantment":"Health","trait":"Sturdy","extra":123},{"slot":"Shoulders","weight":"Medium","set":"Iceheart","quality":"Epic","trait":"Divines"},{},{},{},{},{},{},{"slot":"Ring 1","set":"Oakensoul Ring","quality":"Mythic","trait":"Infused","enchantment":"Magicka Recovery"}],"weapons":[{"type":"Frost Staff","quality":"Legendary","trait":"Defending","set":"Winter's Respite","enchantment":"Crusher"}],"skills":["Frost Cloak","Polar Wind","Frost Clench","Gripping Shards","Bull Netch","Permafrost"],"priorities":"Maintain armor and crowd control.","strengths":"Group protection","notes":"First line\nSecond line","custom":{"keep":true}},
{"id":"heal","name":"Green Balance","characterId":"a","role":"Healer","status":"Tested","weapon":"Restoration Staff","weaponQuality":"Superior","sets":"Sanctuary"},
{"id":"bow","name":"Hawk’s Eye","characterId":"b","role":"DPS","status":"Experimental"},
{"id":"spare","name":"Solo expedition","characterId":"","role":"Hybrid","status":"Experimental"}],
"playerTests":[{"id":"t1","playerBuildId":"ice","title":"Ice trial","date":"2026-12-18","attachments":[{"id":"one"},{"id":"two"}]},{"id":"t2","buildSnapshot":{"id":"ice","notes":"Old notes"},"title":"Survival","date":"2026-12-14"},{"id":"t3","buildId":"heal","attachments":[{"id":"keep"}]}],
"companionTests":[{"id":"c1","companionId":"sharp","buildId":"ice","playerBuildId":"ice","playerBuildSnapshot":{"id":"ice","notes":"Old notes"},"companionBuildSnapshot":{"id":"ice","name":"Preserve"},"measurements":{"damage":10},"attachments":[{"id":"photo"}]},{"id":"c2","playerBuildSnapshot":{"id":"ice","armor":[{}]}},{"id":"c3","buildId":"ice","playerBuildId":"heal","playerBuildSnapshot":{"id":"heal"}}]})
}
#[test]
fn player_delete_warning_cancel_commit_restore() {
    use player::Action::*;
    let (mut a, dir) = isolated("pdelete");
    a.setup = None;
    let original = demo_builds();
    a.store.start(&mut a.reference, original.clone()).unwrap();
    let path = a.store.path.clone();
    let before = std::fs::read(&path).unwrap();
    let id = "ice".to_string();
    assert_eq!(player::impact(&original, &id), (2, 2, 2));
    for act in [
        Delete(id.clone()),
        View(id.clone()),
        Ask(id.clone()),
        Delete("heal".into()),
        Cancel,
    ] {
        let _ = a.update(Msg::Player(act));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    assert!(a.player.page == player::Page::Detail);
    for act in [Ask(id.clone()), Delete(id.clone())] {
        let _ = a.update(Msg::Player(act));
    }
    a.store = store::Store::open(path.clone(), &mut a.reference);
    let d = &a.reference.data;
    assert_eq!(d["playerBuilds"].as_array().unwrap().len(), 3);
    assert_eq!(
        d["playerTests"],
        serde_json::json!([original["playerTests"][2]])
    );
    assert_eq!(d["characters"][0]["activeBuildId"], "heal");
    assert_eq!(d["characters"][1]["activeBuildId"], "bow");
    let mut kept = original["companionTests"].clone();
    for i in [0, 1] {
        kept[i]["playerBuildId"] = serde_json::json!("");
        kept[i]["playerBuildSnapshot"] = serde_json::Value::Null
    }
    assert_eq!(d["companionTests"], kept);
    assert_eq!(player::impact(d, &id), (0, 0, 0));
    a.store.restore(&mut a.reference).unwrap();
    assert_eq!(a.reference.data, original);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn player_navigation_guard() {
    use player::Action::*;
    let (mut a, dir) = isolated("guard");
    a.setup = None;
    a.store.start(&mut a.reference, demo_builds()).unwrap();
    let _ = a.update(Msg::Page(7));
    let _ = a.update(Msg::Player(New));
    let _ = a.update(Msg::Player(Change("/name".into(), "My draft".into())));
    let _ = a.update(Msg::Page(0));
    assert_eq!(a.page, 7);
    assert!(a.player.leave.is_some());
    let _ = a.update(Msg::Player(Keep));
    assert_eq!(a.player.draft["name"], "My draft");
    let _ = a.update(Msg::Page(8));
    let _ = a.update(Msg::Player(Discard));
    assert_eq!(a.page, 8);
    assert!(a.player.draft.is_null());
    let _ = std::fs::remove_dir_all(dir);
}
#[test]
fn player_build_lifecycle() {
    use player::Action::*;
    let (mut a, dir) = isolated("pbuild");
    a.setup = None;
    let mut input = demo_builds();
    input["characters"][0]["activeBuildId"] = serde_json::json!("");
    input["activePlayerBuildId"] = serde_json::json!("heal");
    a.store.start(&mut a.reference, input.clone()).unwrap();
    let run = |a: &mut App, x| {
        let _ = a.update(Msg::Player(x));
    };
    run(&mut a, View("heal".into()));
    assert_eq!(a.player.draft["weapons"][0]["type"], "Restoration Staff");
    run(&mut a, New);
    run(&mut a, Save);
    assert!(a.player.page == player::Page::Editor);
    assert_eq!(a.reference.data, input);
    for (path, value) in [
        ("/name", "Dusk"),
        ("/characterId", "a"),
        ("/armor/9/quality", "Mythic"),
        ("/weapons/0/type", "Axe"),
        ("/weapons/0/offHand/type", "Dagger"),
        ("/weapons/0/offHand/quality", "Epic"),
        ("/weapons/1/type", "Bow"),
        ("/skills/11", "Dawnbreaker"),
    ] {
        run(&mut a, Change(path.into(), value.into()))
    }
    run(&mut a, Save);
    let key = a.player.selected.clone();
    assert_eq!(a.reference.data["characters"][0]["activeBuildId"], "heal");
    assert_eq!(a.player.draft["weapons"][0]["offHand"]["type"], "Dagger");
    assert_eq!(a.player.draft["skills"][11], "Dawnbreaker");
    assert_eq!(a.player.draft["armor"][9]["quality"], "Mythic");
    assert_eq!(a.player.draft["weapons"][1]["type"], "Bow");
    run(&mut a, Activate(key.clone()));
    assert_eq!(a.reference.data["characters"][0]["activeBuildId"], key);
    run(&mut a, Edit(key.clone()));
    run(&mut a, Change("/characterId".into(), "b".into()));
    run(&mut a, Save);
    assert_eq!(a.reference.data["characters"][0]["activeBuildId"], "ice");
    assert_eq!(a.reference.data["characters"][1]["activeBuildId"], "bow");
    run(&mut a, Edit("ice".into()));
    run(&mut a, Change("/armor/0/set".into(), "New set".into()));
    run(&mut a, Save);
    assert_eq!(a.player.draft["armor"][0]["extra"], 123);
    assert_eq!(a.player.draft["notes"], "First line\nSecond line");
    run(&mut a, Duplicate("ice".into()));
    assert_ne!(a.player.selected, "ice");
    assert_eq!(a.player.draft["status"], "Experimental");
    assert_eq!(a.player.draft["custom"]["keep"], true);
    assert_eq!(a.reference.data["playerTests"], input["playerTests"]);
    assert_eq!(a.reference.data["companionTests"], input["companionTests"]);
    std::fs::remove_dir_all(dir).unwrap();
}

fn demo_tasks() -> serde_json::Value {
    use serde_json::json;
    let mut v = demo_builds();
    v["startingBalances"] = json!({"bank":600,"carried":175});
    v["transactions"] = json!([{"kind":"transfer","fromAccount":"carried","toAccount":"bank","amount":100},{"kind":"income","account":"carried","amount":70},{"kind":"expense","account":"bank","amount":20}]);
    v["items"] = json!([
    {"id":"d","type":"daily","category":"Crafting","title":"Crafting writs","subtitle":"Finish the seven daily writs","useNumeric":true,"current":3,"target":7,"unit":"writs","characterId":"a","pinned":true},
    {"id":"w","type":"weekly","category":"PvE","title":"Weekly trials","pinned":true,"subtasks":[{"id":"s1","title":"Cloudrest","completed":true},{"id":"s2","title":"Sunspire"}]},
    {"id":"g","type":"goal","category":"Exploration","title":"Northern skyshards","useNumeric":true,"current":3,"target":6,"unit":"shards","subtasks":[{"title":"Western Skyrim","completed":true,"contribution":3},{"title":"The Reach","completed":false,"contribution":3}],"extra":"preserve"},
    {"id":"g6","type":"goal","category":"Economy","title":"Manor Reserve","unit":"gold","target":1000},
    {"id":"f","type":"goal","category":"PvE","title":"First veteran dungeon","completed":true},
    {"id":"d2","type":"daily","category":"PvE","title":"Random dungeon","completed":true},
    {"id":"d3","type":"daily","category":"General","title":"Mount training","characterId":"b"}
    ]);
    v
}
#[test]
fn dashboard_steps_persist_separately_and_keep_progress() {
    use tasks::Action::*;
    let (mut a, dir) = isolated("dashboard-steps");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    let run = |a: &mut App, x| {
        let _ = a.update(Msg::Tracker(x));
    };
    let before = a.reference.data["items"].clone();
    run(&mut a, ToggleDashboardSteps("w".into()));
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&a.store.path).unwrap()).unwrap();
    let key = "nativeCollapsedDashboardTasks";
    assert_eq!(saved["settings"][key], serde_json::json!(["w"]));
    assert_eq!(saved["items"], before);
    run(&mut a, ToggleSteps("w".into()));
    run(&mut a, ToggleDashboardSteps("w".into()));
    assert_eq!(a.reference.data["settings"][key], serde_json::json!([]));
    assert_eq!(
        a.reference.data["settings"]["nativeCollapsedTasks"],
        serde_json::json!(["w"])
    );
    run(&mut a, Sub("w".into(), 1));
    assert_eq!(a.reference.data["items"][1]["completed"], true);
    run(&mut a, ToggleDashboardSteps("w".into()));
    run(&mut a, Sub("w".into(), 1));
    assert_eq!(a.reference.data["items"][1]["completed"], false);
    assert_eq!(a.reference.data["settings"][key], serde_json::json!(["w"]));
    run(&mut a, Ask("w".into()));
    run(&mut a, Delete("w".into()));
    assert_eq!(a.reference.data["settings"][key], serde_json::json!([]));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn tasks_progress_archive_pins_and_manual_reset() {
    use tasks::Action::*;
    let (mut a, dir) = isolated("goals");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    let run = |a: &mut App, x| {
        let _ = a.update(Msg::Tracker(x));
    };
    let goal = |a: &App| a.reference.data["items"][2].clone();
    run(&mut a, Sub("g".into(), 1));
    assert_eq!(goal(&a)["completed"], true);
    assert_eq!(goal(&a)["current"], 6);
    run(&mut a, Archive(true));
    run(&mut a, Sub("g".into(), 1));
    assert!(!a.tasks.archive);
    assert_eq!(goal(&a)["current"], 3);
    assert_eq!(goal(&a)["extra"], "preserve");
    run(&mut a, Done("d".into()));
    assert!(!tasks::pinned(&a.reference.data["items"][0], ""));
    run(&mut a, Reset(0));
    run(&mut a, Cancel);
    run(&mut a, Confirm(0));
    assert_eq!(a.reference.data["items"][0]["completed"], true);
    run(&mut a, Reset(0));
    run(&mut a, Confirm(0));
    assert!(tasks::pinned(&a.reference.data["items"][0], "a"));
    assert!(!tasks::pinned(&a.reference.data["items"][0], "b"));
    run(&mut a, Pin("d".into()));
    assert!(!tasks::pinned(&a.reference.data["items"][0], ""));
    assert_eq!(goal(&a)["current"], 3);
    run(&mut a, Sub("w".into(), 1));
    assert_eq!(a.reference.data["items"][1]["completed"], true);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn task_authoring_persistence_and_deletion() {
    use tasks::Action::*;
    let (mut a, dir) = isolated("task-edit");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    let _ = a.update(Msg::Page(2));
    for action in [
        Edit(None),
        Set("title".into(), "Daily test".into()),
        Set("characterId".into(), "b".into()),
        Flag("useNumeric".into(), true),
        Set("target".into(), "5".into()),
        AddPart,
        Set("/subtasks/0/title".into(), "Explore".into()),
        Set("/subtasks/0/contribution".into(), "2".into()),
        Save,
    ] {
        let _ = a.update(Msg::Tracker(action));
    }
    let key = a.reference.rows("items").last().unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let _ = a.update(Msg::Tracker(Sub(key.clone(), 0)));
    a.store = store::Store::open(a.store.path.clone(), &mut a.reference);
    let t = a.reference.rows("items").last().unwrap();
    assert_eq!(t["current"], 2);
    assert_eq!(t["characterName"], "Lysa");
    assert_eq!(t["completed"], false);
    let before = a.reference.data.clone();
    for action in [Ask(key.clone()), Cancel, Delete(key.clone())] {
        let _ = a.update(Msg::Tracker(action));
    }
    assert_eq!(a.reference.data, before);
    for action in [Ask(key.clone()), Delete(key)] {
        let _ = a.update(Msg::Tracker(action));
    }
    assert_eq!(a.reference.rows("items").len(), 7);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn economy_owns_legacy_goals_and_preserves_backup_links() {
    use crate::tasks::Action::*;
    use serde_json::json;
    let (mut app,dir)=isolated("gold-links");
    app.setup=None;
    let source=json!({"schemaVersion":1,"settings":{"timeZone":"America/New_York"},"characters":[],
        "items":[{"type":"goal","id":"g6","title":"Bank reserve","category":"Economy","target":1500,"pinned":true,"subtitle":"Keep this"},
                 {"type":"goal","id":"manual","title":"Gold crafting","category":"Crafting","current":1,"target":2}],
        "startingBalances":{"carried":500,"bank":1000},
        "transactions":[{"date":"2026-12-01","kind":"transfer","fromAccount":"carried","toAccount":"bank","amount":300},
                        {"date":"2026-12-02","kind":"income","amount":100,"reconciliation":true}]});
    let file=dir.join("old.json");
    std::fs::write(&file,serde_json::to_vec(&source).unwrap()).unwrap();
    let imported=backup::prepare(&file,false).unwrap();
    app.store.start(&mut app.reference,imported.data).unwrap();
    let _=app.update(Msg::Page(11));
    let old=economy::featured_goal(&app.reference.data,"").unwrap();
    assert_eq!(tasks::amount(&app.reference.data,old),Some(1300));
    assert!(!tasks::pinned(old,""));
    for action in [Edit(None),Set("title".into(),"New home".into()),Set("target".into(),"2000".into()),Save]{
        let _=app.update(Msg::Tracker(action));
    }
    assert_eq!(app.reference.rows("items").len(),3,"{}",app.store.notice);
    let id=journal::val(&app.reference.data["items"][2]["id"]);
    let _=app.update(Msg::Tracker(GoldFeature(id.clone())));
    let goal=economy::featured_goal(&app.reference.data,"").unwrap();
    assert_eq!(tasks::amount(&app.reference.data,goal),Some(1600));
    for action in [Ask(id.clone()),Cancel,Delete(id.clone())] {
        let _=app.update(Msg::Tracker(action));
    }
    assert_eq!(app.reference.rows("items").len(),3);
    let d=&app.reference.data;
    assert_eq!(d["items"][0],source["items"][0]);
    assert_eq!(d["items"][1],source["items"][1]);
    assert_eq!(d["transactions"],source["transactions"]);
    let zip=dir.join("roundtrip.zip");
    backup::export(&dir,&zip,d.clone(),Some(&app.planner)).unwrap();
    let restored=backup::prepare(&zip,false).unwrap();
    assert!(restored.data.get("notes").is_none());
    assert_eq!(restored.data["items"],d["items"]);
    assert_eq!(economy::featured_goal(&restored.data,"").unwrap()["title"],"New home");
    for action in [Ask(id.clone()),Delete(id)] {
        let _=app.update(Msg::Tracker(action));
    }
    let d=&app.reference.data;
    assert_eq!(d["items"],source["items"]);
    assert_eq!(d["transactions"],source["transactions"]);
    assert_eq!(d["startingBalances"],source["startingBalances"]);
    assert!(d["settings"].get("featuredGoldGoal").is_none());
    assert_eq!(economy::featured_goal(d,"").unwrap()["id"],"g6");
    for a in [GoldManage(true),GoldArchive("g6".into(),true),GoldTab(true)] {
        let _=app.update(Msg::Tracker(a));
    }
    assert!(app.tasks.archived_gold);
    assert!(economy::featured_goal(&app.reference.data,"").is_none());
    assert_eq!(app.reference.data["items"][0]["archived"],true);
    assert_eq!(app.reference.data["transactions"],source["transactions"]);
    for a in [GoldArchive("g6".into(),false),GoldTab(false)] {
        let _=app.update(Msg::Tracker(a));
    }
    assert!(!app.tasks.archived_gold);
    assert_eq!(economy::featured_goal(&app.reference.data,"").unwrap()["id"],"g6");
    let _=app.update(Msg::Tracker(GoldArchive("g6".into(),true)));
    for action in [Ask("g6".into()),Delete("g6".into())] {
        let _=app.update(Msg::Tracker(action));
    }
    assert!(economy::featured_goal(&app.reference.data,"").is_none());
    assert_eq!(app.reference.rows("items").len(),1);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn savings_estimates_exclude_transfers_and_follow_ledger_edits(){
    use serde_json::json;
    let today=chrono::NaiveDate::from_ymd_opt(2026,12,30).unwrap();
    let mut d=json!({"transactions":[
        {"date":"2026-12-01","kind":"income","amount":400,"reconciliation":true},
        {"date":"2026-12-02","kind":"transfer","amount":5000},
        {"date":"2026-12-30","kind":"expense","amount":100}],
        "items":[{"id":"n","category":"Economy","type":"goal","economyMetric":"netProfit","target":300}]});
    let rate=economy::savings_rate(&d,today);
    assert_eq!(rate,Ok(300));
    assert!(economy::projection(&rate,30,today).contains("2027-01-02"));
    assert!(tasks::completed(&d,&d["items"][0]));
    d["transactions"][2]["amount"]=json!(410);
    assert!(!tasks::completed(&d,&d["items"][0]));
    assert!(economy::savings_rate(&d,today).is_err());
}
#[test]
fn live_gold() {
    let v = demo_tasks();
    let mut g = v["items"][3].clone();
    assert_eq!(tasks::amount(&v, &g), Some(680));
    g["economyMetric"] = serde_json::json!("total");
    assert_eq!(tasks::amount(&v, &g), Some(825));
    g["economyMetric"] = serde_json::json!("netProfit");
    assert_eq!(tasks::amount(&v, &g), Some(50));
}
#[test]
fn cycle_recovery_on_disk() {
    use chrono::{DateTime, Utc};
    let at = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let (mut a, dir) = isolated("cycle");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    a.cycle_check(at("2026-12-14T05:55:00Z"), false).unwrap();
    assert_eq!(a.reference.data["items"], demo_tasks()["items"]);
    assert!(!a.store.backup().exists());
    a.cycle_check(at("2026-12-14T06:00:00Z"), false).unwrap();
    assert_eq!(a.reference.data["items"][0]["current"], 0);
    a.store.restore(&mut a.reference).unwrap();
    a.cycle_check(at("2026-12-14T06:01:00Z"), true).unwrap();
    a.cycle_check(at("2026-12-14T06:02:00Z"), false).unwrap();
    assert_eq!(a.reference.data["items"], demo_tasks()["items"]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_to_dashboard_and_build() {
    let (mut a, dir) = isolated("settings15");
    a.setup = None;
    a.store.start(&mut a.reference, demo_tasks()).unwrap();
    let _ = a.update(Msg::Page(13));
    let _ = a.update(Msg::ArrangeWidgets);
    assert_eq!(a.page, 0);
    assert!(a.dashboard_customizing);
    let _ = a.update(Msg::Tracker(tasks::Action::DashboardCustomize));
    let _ = a.update(Msg::ActiveBuild("ice".into()));
    assert_eq!(a.page, 7);
    assert!(a.player.page == player::Page::Detail);
    assert_eq!(a.player.draft["name"], "Winter’s Watch");
    std::fs::remove_dir_all(dir).unwrap()
}

#[test]
fn roster_pointer_events() {
    use iced_core::{clipboard, mouse, Event, Point};
    let (mut a, dir) = isolated("mouse153");
    a.setup = None;
    let before = demo_party();
    a.store.start(&mut a.reference, before.clone()).unwrap();
    let _ = a.update(Msg::Page(6));
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::typography::test_font(),
        Pixels(16.),
    ));
    let mut cache = Default::default();
    let end = Point::new(820., 350.);
    for (point, event) in [
        (
            Point::new(420., 350.),
            mouse::Event::ButtonPressed(mouse::Button::Left),
        ),
        (end, mouse::Event::CursorMoved { position: end }),
        (end, mouse::Event::ButtonReleased(mouse::Button::Left)),
    ] {
        let mut messages = Vec::new();
        let mut ui = iced_runtime::UserInterface::build(
            a.view(),
            Size::new(1440., 900.),
            cache,
            &mut renderer,
        );
        let _ = ui.update(
            &[Event::Mouse(event)],
            mouse::Cursor::Available(point),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        cache = ui.into_cache();
        for message in messages {
            let _ = a.update(message);
        }
    }
    assert_eq!(a.comp_drag, None);
    assert_eq!(
        a.reference.data["companions"][1]["id"],
        before["companions"][0]["id"]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn deleting_a_character_only_clears_its_own_filter() {
    use serde_json::json;
    let (mut a, dir) = isolated("delete-filter");
    a.setup = None;
    let mut v = crate::setup::fresh();
    v["characters"] = json!([{"id":"one","name":"One"},{"id":"two","name":"Two"}]);
    v["settings"]["nativeTaskCharacter"] = json!("one");
    a.store.start(&mut a.reference, v).unwrap();
    a.tasks.who = "one".into();
    let _ = a.update(Msg::RemoveCharacter("one".into()));
    let _ = a.update(Msg::CancelRemoval);
    assert_eq!(a.tasks.who, "one");
    let _ = a.update(Msg::RemoveCharacter("two".into()));
    let _ = a.update(Msg::ConfirmRemoval);
    assert_eq!(a.tasks.who, "one");
    assert_eq!(a.reference.data["settings"]["nativeTaskCharacter"], "one");
    a.store.restore(&mut a.reference).unwrap();
    let _ = a.update(Msg::RemoveCharacter("one".into()));
    let _ = a.update(Msg::ConfirmRemoval);
    let _ = a.update(Msg::Page(2));
    assert_eq!(a.tasks.who, "");
    assert!(tasks::matches_character(
        &json!({"characterId":"two"}),
        &a.tasks.who
    ));
    let saved = store::checked(&std::fs::read(&a.store.path).unwrap()).unwrap();
    assert_eq!(saved["settings"]["nativeTaskCharacter"], "");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn section_report_opens_without_a_search_overlay() {
    let (mut app, dir) = isolated("home-report");
    app.setup = None;
    let mut data = setup::fresh();
    data["companionTests"] = serde_json::json!([{"id":"first","title":"Sharpfang"}]);
    app.store.start(&mut app.reference, data).unwrap();
    let _ = app.update(Msg::Page(17));
    let _ = app.update(Msg::Find(ui::find::Action::Report(true, "first".into())));
    assert_eq!(app.page, 15);
    assert_eq!(app.journal.draft["id"], "first");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn companion_daily_navigation_and_storage() {
    use routines::{Action as R, Edit as E};
    let (mut app,dir)=isolated("routines");
    app.setup=None;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    let _=app.update(Msg::Page(2));
    for a in [R::Show(true), R::Edit(1,E::Expand), R::Edit(0,E::All), R::Ask(true), R::Ask(false)] {
        let _=app.update(Msg::Routine(a));
    }
    let saved=store::checked(&std::fs::read(&app.store.path).unwrap()).unwrap();
    let cards=routines::board(&saved).unwrap();
    assert!(cards[0].expanded && cards[0].complete());
    assert!(!cards[1].expanded);
    for a in [R::Ask(true), R::Reset, R::Profile(0)] {let _=app.update(Msg::Routine(a));}
    assert_eq!(app.page,6);
    assert!(!routines::board(&app.reference.data).unwrap()[0].complete());
    let _=app.update(Msg::Routine(R::Show(true)));
    let _=app.update(Msg::Routine(R::Journal("comp_bastian".into())));
    assert_eq!(app.page,15);
    assert!(app.journal.companion_list);
    assert_eq!(app.journal.draft["companionId"],"comp_bastian");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn routine_edits_and_sound_events(){
    use routines::{Action as R,Edit as E};
    use sounds::Cue::*;
    let (mut app,dir)=isolated("routine-sounds");
    app.setup=None;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    let _=app.update(Msg::Page(2));
    let _=sounds::take();
    for action in [R::Show(true),R::Begin(0),R::Edit(0,E::Delete(0)),R::Cancel,R::Filter(1),R::Include(1,false),R::Auto(true)]{
        let _=app.update(Msg::Routine(action));
    }
    assert!(sounds::take().is_empty());
    assert!(!routines::included(&app.reference.data,1));
    assert_eq!(routines::board(&app.reference.data).unwrap()[0].activities.len(),3);
    for action in [R::Edit(0,E::Done(0,true)),R::Edit(0,E::All),R::Edit(0,E::All),R::Edit(0,E::Done(0,false)),R::Begin(0),R::Edit(0,E::Notes("Test".into())),R::Save,R::Ask(true),R::Reset]{
        let _=app.update(Msg::Routine(action));
    }
    assert_eq!(sounds::take(),vec![Step,Task,Undo]);
    let saved=store::checked(&std::fs::read(&app.store.path).unwrap()).unwrap();
    assert_eq!(routines::board(&saved).unwrap()[0].notes,"Test");
    assert_eq!(saved["settings"]["routineFilter"],1);
    for action in [R::ToggleEntry(4), R::TypeDaily(4,"Daily hunt".into()), R::PinNew(4,true), R::ToggleEntry(4)] {
        let _ = app.update(Msg::Routine(action));
    }
    assert_eq!(app.routines.adding, None);
    assert_eq!(app.routines.pending[4], "Daily hunt");
    assert!(app.routines.pin_new[4]);
    for action in [R::ToggleEntry(4), R::AddDaily(4)]{
        let _=app.update(Msg::Routine(action));
    }
    assert!(sounds::take().is_empty());
    let after=store::checked(&std::fs::read(&app.store.path).unwrap()).unwrap();
    let cards=routines::board(&after).unwrap();
    assert_eq!(cards[4].activities.last().unwrap().title,"Daily hunt");
    assert!(cards[4].pins.contains(&3));
    assert!(app.routines.pending[4].is_empty() && !app.routines.pin_new[4]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_one_recap_only_after_confirmation() {
    use session::Action::{AskDelete,DeleteSession,KeepSession,Recap};
    use serde_json::json;
    let (mut app,dir)=isolated("delete-session");
    app.setup=None;
    let mut source=json!({"schemaVersion":1,"characters":[],"items":[],"settings":{},
        "companionTests":[{"id":"saved","title":"Sharpfang"}],
        "playSessions":{"active":{"name":"Today"},"templates":[{"name":"Repeat"}],
        "history":[{"name":"Dungeon","finished":"2026-12-29"},
                   {"name":"Dungeon","finished":"2026-12-28","steps":[{"report":"saved"}]}]}});
    app.store.start(&mut app.reference,source.clone()).unwrap();
    app.page=0;
    app.play.open=true;
    for a in [Recap(1), AskDelete(1), KeepSession, DeleteSession] {
        let _=app.session_update(a);
    }
    assert_eq!(app.reference.data,source);
    assert_eq!(app.play.recap,Some(1));
    let _=app.session_update(AskDelete(1));
    assert!(app.play.deleting.is_some());
    let _=app.session_update(DeleteSession);
    let removed=source["playSessions"]["history"].as_array_mut().unwrap().remove(1);
    assert_eq!(app.reference.data[recovery::BIN][0]["row"],removed);
    source[recovery::BIN]=app.reference.data[recovery::BIN].clone();
    assert_eq!(app.reference.data,source);
    assert!(app.play.recap.is_none());
    let _=app.session_update(AskDelete(0));
    app.reference.data["playSessions"]["history"][0]["name"]=json!("Replacement");
    let _=app.session_update(DeleteSession);
    assert_eq!(app.reference.data["playSessions"]["history"][0]["name"],"Replacement");
    std::fs::remove_dir_all(dir).unwrap();
}

fn history_demo()->serde_json::Value{
    use serde_json::json;
    let mut d=demo_party();
    let mut a=d["companions"][4]["builds"][0].clone();
    a["skills"][1]=json!("Fetcher Infection");
    a["updatedAt"]=json!("2026-12-27T16:00:00Z");
    let mut b=a.clone();
    b["skills"][1]=json!("Petal of the Hunter");
    b["updatedAt"]=json!("2026-12-28T16:00:00Z");
    versions::remember(&mut d,"comp_sharp",&a,&b).unwrap();
    d["companions"][4]["builds"][0]=b.clone();
    d["companionTests"]=json!([
        {"id":"first","date":"2026-12-27","companionId":"comp_sharp","buildId":"b4","target":"Sharpfang","companionBuildSnapshot":a,"measurements":{"damageDuration":450,"lowestHealth":36}},
        {"id":"second","date":"2026-12-28","companionId":"comp_sharp","buildId":"b4","target":"Sharpfang","companionBuildSnapshot":b,"measurements":{"damageDuration":570,"lowestHealth":60}}
    ]);
    d
}
#[test]
fn restore_and_duplicate_keep_two_sharpfang_reports(){
    use versions::{Action::*,Key,timeline};
    let (mut app,dir)=isolated("versions-sharp");
    app.setup=None;
    let d=history_demo();
    app.store.start(&mut app.reference,d.clone()).unwrap();
    let _=app.update(Msg::Page(6));
    let key=Key::new("comp_sharp","b4");
    let list=timeline(&d,&key);
    assert_eq!(list[0].reports[0].0,0);
    assert_eq!(list[1].reports[0].0,1);
    for action in [Open(key.clone()),Confirm(true),Restore,Open(key.clone()),Pick(true,1),Copy]{
        let _=app.update(Msg::Version(action));
    }
    let now=&app.reference.data;
    assert_eq!(now["companionTests"],d["companionTests"]);
    let list=timeline(now,&key);
    assert_eq!(list.len(),3);
    assert_eq!(list[2].build["skills"][1],"Fetcher Infection");
    assert!(list[2].reports.is_empty());
    assert_eq!(now["companions"][4]["builds"][1]["skills"][1],"Petal of the Hunter");
    assert_eq!(list[1].reports[0].0,1);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn player_history_survives_backup(){
    use player::Action::*;
    let (mut app,dir)=isolated("versions-player");
    app.setup=None;
    let mut data=demo_builds();
    data["playerTests"]=serde_json::json!([]);
    data["companionTests"]=serde_json::json!([]);
    app.store.start(&mut app.reference,data).unwrap();
    let _=app.update(Msg::Page(7));
    for x in [Edit("ice".into()),Change("/skills/0".into(),"Frost Reach".into()),Save]{
        let _=app.update(Msg::Player(x));
    }
    let zip=dir.join("history.zip");
    backup::export(&dir,&zip,app.reference.data.clone(),Some(&app.planner)).unwrap();
    let restored=backup::prepare(&zip,false).unwrap();
    let list=versions::timeline(&restored.data,&versions::Key::new("","ice"));
    assert_eq!(list.len(),2);
    assert_eq!(list[1].build["skills"][0],"Frost Reach");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_plan_toggle_does_not_interrupt_encounter(){
    use session::{Action::*,Control};
    let (mut app,dir)=isolated("plan-toggle");
    app.setup=None;
    let data=serde_json::json!({"schemaVersion":1,"settings":{},"items":[],"characters":[],
        "playSessions":{"active":{"name":"Test","steps":[{"kind":"Companion test","title":"Sharpfang"}]}}});
    app.store.start(&mut app.reference,data.clone()).unwrap();
    app.page=0;
    for a in [Open(true),Encounter(Control::Start)] {let _=app.session_update(a);}
    assert!(!app.play.plan_expanded);
    let data=app.reference.data.clone();
    assert!(data["playSessions"]["active"]["checkpoint"].is_number());
    for state in [true,false] {
        let _=app.session_update(ShowPlan(state));
        assert_eq!(app.play.plan_expanded,state);
        assert!(app.play.fight.as_ref().unwrap().running());
        assert_eq!(app.reference.data,data);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn scene_switches_and_round_trips(){
    use serde_json::json;
    use scenery::Action::*;
    let (mut app,dir)=isolated("dashboard-art");
    app.setup=None;
    let mut data=setup::fresh();
    data["characters"]=json!([{"id":"player","name":"Warden"}]);
    data["companions"]=json!([{"id":"sharp","name":"Sharp-as-Night"}]);
    data["playSessions"]=json!({"active":{"character":"player","companion":"sharp","zone":"Blackwood","name":"Session"}});
    app.store.start(&mut app.reference,data).unwrap();
    app.page=0;
    let pair=scenery::scope("player","sharp");
    let who=scenery::scope("player","");
    let jpeg=companions::banner::import(include_bytes!("../assets/blackwood.webp")).unwrap();
    for a in [Settings,Config("glass",json!(true)),Config("zones",json!(true)),Scope("zone:blackwood".into()),Art("blackwood".into(),"".into()),
        Scope(who.clone()),Art("classic".into(),"".into()),Scope(pair.clone()),Config("perScene",json!(true))]{
        let _=app.scene_update(a);
    }
    app.scenery.editor.as_mut().unwrap()["art"][&pair]=json!({"kind":"local","bannerJpeg":jpeg,"bannerZoom":120});
    for a in [Apply,Free(true),Lock("economy".into(),true),Visible("session".into(),false)]{let _=app.scene_update(a);}
    let d=&app.reference.data;
    assert_eq!(scenery::current(d,""),pair);
    let key=scenery::layout_key(d,"",false);
    assert_ne!(key,scenery::layout_key(d,"",true));
    assert_eq!(d["settings"]["freeBoards"][&key]["locked"]["economy"],true);
    let zip=dir.join("scene.zip");
    backup::export(&dir,&zip,d.clone(),Some(&app.planner)).unwrap();
    let mut back=backup::prepare(&zip,false).unwrap().data;
    assert_eq!(back["settings"]["dashboardArt"],d["settings"]["dashboardArt"]);
    assert_eq!(back["settings"]["freeBoards"],d["settings"]["freeBoards"]);
    back["settings"]["dashboardArt"]["art"][&pair]=json!(null);
    assert_eq!(scenery::current(&back,""),who);
    back["settings"]["dashboardArt"]["art"][&who]=json!(null);
    assert_eq!(scenery::current(&back,""),"zone:blackwood");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compact_and_full_share_encounter_notes_and_plan(){
    use pocket::Action as P;
    use session::{Action as S,Control};
    let (mut app,dir)=isolated("compact-session");
    app.setup=None;
    let mut data=demo_party();
    data["companionTests"]=serde_json::json!([]);
    data["playSessions"]=serde_json::json!({"active":{"name":"Test","companion":"comp_sharp","build":"b4",
        "steps":[{"title":"Travel","kind":"Custom"},{"title":"Sharpfang","kind":"Companion test"}]}});
    app.store.start(&mut app.reference,data).unwrap();
    app.page=0;
    let _=app.update(Msg::Pocket(P::Enter(None,false)));
    assert!(app.pocket.full.is_some());
    let _=app.update(Msg::Session(S::Complete(0)));
    let _=app.update(Msg::Session(S::Encounter(Control::Start)));
    let _=app.update(Msg::Pocket(P::Fold));
    assert!(app.pocket.folded);
    let _=app.update(Msg::Pocket(P::Full));
    assert!(app.pocket.full.is_none());
    assert!(app.play.fight.as_ref().unwrap().running());
    let _=app.update(Msg::Session(S::Field("notes","Held aggro".into())));
    let _=app.update(Msg::Pocket(P::Enter(None,false)));
    let _=app.update(Msg::Session(S::Encounter(Control::Stop)));
    let plan=session::read(&app.reference.data).unwrap().active.unwrap();
    assert_eq!(plan.notes,"Held aggro");
    assert!(plan.steps[0].done);
    let duration=plan.steps[1].recorded.unwrap();
    let _=app.update(Msg::Pocket(P::Record));
    assert_eq!(app.page,15);
    assert_eq!(app.journal.planned,Some(1));
    assert!(app.pocket.full.is_none());
    assert_eq!(app.journal.draft["measurements"]["damageDuration"]["value"],session::time(duration));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_tracks_external_progress_skip_revisit_and_timer_recovery(){
    use session::{Action as A,Control};
    let (mut app,dir)=isolated("session-external-progress");
    app.setup=None;
    app.page=0;
    let mut d=setup::fresh();
    d["items"]=serde_json::json!([{"id":"w","type":"daily","title":"Writs","pinned":true,
        "useNumeric":true,"current":0,"target":2,"completed":false}]);
    app.store.start(&mut app.reference,d).unwrap();
    for a in [A::Open(true),A::New(usize::MAX),A::Field("name","Morning".into()),
        A::Add("Task".into(),"Writs".into(),"w".into()),
        A::Add("Player test".into(),"Boss".into(),String::new()),A::Save(false)]{
        let _=app.update(Msg::Session(a));
    }
    let _=app.update(Msg::Pocket(pocket::Action::Enter(None,false)));
    for _ in 0..2{let _=app.update(Msg::Tracker(tasks::Action::Adjust("w".into(),1)));}
    let mut view=session::read(&app.reference.data).unwrap().active.unwrap();
    session::refresh(&app,&mut view);
    assert_eq!(view.selected,1,"{}",app.store.notice);
    let _=app.update(Msg::Session(A::Encounter(Control::Start)));
    let saved=store::checked(&std::fs::read(&app.store.path).unwrap()).unwrap();
    let plan=session::read(&saved).unwrap().active.unwrap();
    assert!(plan.steps[0].done && plan.selected==1 && plan.checkpoint.is_some());
    app.play=Default::default();
    for a in [A::Open(true),A::Recover(false),A::Skip,A::Complete(0),A::Skip]{
        let _=app.update(Msg::Session(a));
    }
    let plan=session::read(&app.reference.data).unwrap().active.unwrap();
    assert!(plan.steps.iter().all(|a|a.skipped && !a.done),"{}",app.store.notice);
    for a in [A::Select(0),A::Complete(0),A::Select(1)]{let _=app.update(Msg::Session(a));}
    let plan=session::read(&app.reference.data).unwrap().active.unwrap();
    assert!(plan.steps[0].done && !plan.steps[1].skipped && plan.selected==1);
    assert_eq!(app.reference.data["items"][0]["current"],2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn plan_picker_history_and_interrupted_encounter(){
    use session::{Action::*,Control};
    let (mut app,dir)=isolated("session-planner-recovery");
    app.setup=None; app.page=0;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    for a in [Open(true),New(usize::MAX),Field("name","Run".into()),Picker(true),
        Mark(("Custom".into(),"Delve".into(),String::new()),true),
        Mark(("Player test".into(),"Trial".into(),String::new()),true),Insert,
        Drag(1),Hover(0),DropStep(true),Save(true),Save(false),Encounter(Control::Start)]{
        let _=app.session_update(a);
    }
    assert!(app.play.fight.is_some(),"{}",app.store.notice);
    app.checkpoint_session();
    app.play=Default::default();
    for a in [Open(true),Recover(true)]{let _=app.session_update(a);}
    let plan=session::read(&app.reference.data).unwrap().active.unwrap();
    assert!(plan.steps[0].recorded.is_some());
    for a in [Encounter(Control::Reset),Encounter(Control::Reset),Skip,Complete(1),Finish,Finish]{let _=app.session_update(a);}
    let zip=dir.join("session.zip");
    backup::export(&dir,&zip,app.reference.data.clone(),Some(&app.planner)).unwrap();
    let book=session::read(&backup::prepare(&zip,false).unwrap().data).unwrap();
    assert_eq!(book.history.len(),1);
    assert_eq!(book.templates.len(),1);
    assert!(book.history[0].steps[0].skipped && book.history[0].steps[1].done);
    let _=app.session_update(Carry(0));
    let next=app.play.draft.unwrap();
    assert_eq!(next.steps.len(),1);
    assert!(!next.steps[0].skipped && next.steps[0].recorded.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn editing_preserves_current_activity_and_replaces_only_the_link(){
    use session::{Action::*,Control};
    let (mut app,dir)=isolated("session-relink");
    app.setup=None;app.page=0;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    app.planner.tasks=vec![Entry{title:"New task".into(),..Default::default()}];
    for a in [Open(true),New(usize::MAX),Field("name","Route".into()),
        Add("Custom".into(),"Current".into(),String::new()),
        Add("Checklist".into(),"Missing".into(),"Missing".into()),
        Field("instructions","Remember the map".into()),Save(false),
        Timing(Control::Start),Timing(Control::Stop),Edit,Expand(1),
        ReplaceSource(1),Mark(("Checklist".into(),"New task".into(),"New task".into()),true),Insert,
        Move(1,0),Save(false)]{
        let _=app.session_update(a);
        assert!(app.store.notice.is_empty(),"{}",app.store.notice);
    }
    let p=session::read(&app.reference.data).unwrap().active.unwrap();
    assert_eq!(p.steps[p.selected].title,"Current");
    assert_eq!(p.steps[0].instructions,"Remember the map");
    assert_eq!(p.steps[0].key,"New task");
    assert!(p.timer_stopped);
    let _=app.session_update(Timing(Control::Start));
    assert!(app.play.clock.running());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_editor_and_multiline_notes(){
    use session::Action::*;
    use iced::widget::text_editor::{Action as Editor,Edit as Change};
    let (mut app,dir)=isolated("session-notes-wrap");
    app.setup=None;app.page=0;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    for a in [Open(true),New(0),Field("zone","Jerall Pass".into()),Expand(1),Move(1,0)]{
        let _=app.session_update(a);
    }
    assert_eq!(app.play.expanded,Some(0));
    let _=app.session_update(InstructionEdit(0,Editor::Edit(Change::Enter)));
    let edited=app.play.draft.as_ref().unwrap().steps[0].instructions.clone();
    assert!(edited.contains('\n'));
    let _=app.session_update(Expand(1));
    let _=app.session_update(InstructionEdit(1,Editor::Edit(Change::Insert('!'))));
    assert!(!app.play.draft.as_ref().unwrap().steps[1].instructions.contains('\n'));
    let _=app.session_update(Save(false));
    for edit in [Change::Insert('A'),Change::Enter,Change::Insert('B')]{
        let _=app.session_update(NoteEdit(Editor::Edit(edit)));
    }
    let _=app.session_update(Open(false));
    let _=app.session_update(Open(true));
    let p=session::read(&app.reference.data).unwrap().active.unwrap();
    assert_eq!(p.zone,"Jerall Pass");
    assert_eq!(p.steps[0].instructions,edited);
    assert_eq!(p.notes,"A\nB");
    assert_eq!(p.steps[0].title,"Repeat the same boss");
    assert!(session::starters().iter().all(|s|s.steps.iter().all(|a|!a.instructions.is_empty())));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn duplicate_session_template_is_independent(){
    use session::Action::*;
    let (mut app,dir)=isolated("template-copy");
    app.setup=None; app.page=0;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    for a in [Open(true),New(0),Save(true),Cancel,Duplicate(0),Cancel]{
        let _=app.session_update(a);
    }
    assert_eq!(session::read(&app.reference.data).unwrap().templates.len(),1);
    for a in [Duplicate(0),Field("name","Second run".into()),Remove(0),Save(false)]{
        let _=app.session_update(a);
    }
    let book=session::read(&app.reference.data).unwrap();
    assert!(book.active.is_none());
    assert_eq!(book.templates.len(),2);
    assert_eq!(book.templates[1].name,"Second run");
    assert_eq!(book.templates[0].steps.len(),book.templates[1].steps.len()+1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compact_layouts_work_without_sessions_and_restore_window(){
    use pocket::{Action as P,Layout};
    use iced::widget::text_editor::{Action as Edit,Edit as Change};
    let (mut app,dir)=isolated("compact-presets");
    app.setup=None;app.page=0;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    let original=Size::new(1254.,783.);
    let pos=Some(iced::Point::new(30.,47.));
    for action in [P::Measured(original,pos,false),P::Choose(0),P::Customize,P::Drag(1),P::Hover(0),P::DropWidget(true),
        P::Toggle(10),P::Glass(true),P::Opacity(63),P::Save,P::Collapse(1),
        P::Watch(session::Control::Start),P::Quick(Edit::Edit(Change::Insert('A'))),P::Choose(2)]{
        let _=app.update(Msg::Pocket(action));
    }
    let d=&app.reference.data;
    assert_eq!(pocket::selected(d),2,"{}",app.store.notice);
    let l=Layout::read(d,0);
    assert_eq!(l.shown[0],1);
    assert!(l.shown.contains(&10) && l.closed.contains(&1) && l.glass && l.opacity==63);
    assert_eq!(Layout::read(d,2).shown,Layout::preset(2).shown);
    assert_eq!(d["settings"]["compactNotes"],"A");
    assert!(!d["playSessions"]["active"].is_object());
    assert!(app.pocket.watch.running() && app.play.fight.is_none());
    let _=app.update(Msg::Viewport(Size::new(465.,720.)));
    let _=app.update(Msg::Pocket(P::Moved(iced::Point::new(72.,54.))));
    let _=app.update(Msg::Pocket(P::Fold));
    let _=app.update(Msg::Viewport(Size::new(360.,164.)));
    let _=app.update(Msg::Pocket(P::Full));
    assert_eq!(app.pocket.restoring,Some((original,false)));
    assert_eq!(Size::new(app.window_width,app.window_height),original);
    // A late folded resize event must not replace the saved bounds with the full-view minimum.
    let _=app.update(Msg::Viewport(Size::new(360.,164.)));
    assert_eq!(Size::new(app.window_width,app.window_height),original);
    assert_eq!(app.pocket.position,pos);
    let _=app.update(Msg::Pocket(P::Settle));
    app.pocket=Default::default();
    let _=app.update(Msg::Pocket(P::Measured(original,pos,true)));
    assert_eq!(app.pocket.location,Some(iced::Point::new(72.,54.)));
    assert_eq!(app.reference.data["settings"]["compactWindow"]["size"],serde_json::json!([465.,720.]));
    let _=app.update(Msg::Pocket(P::Full));
    assert_eq!(app.pocket.restoring,Some((original,true)));
    let zip=dir.join("compact.zip");
    backup::export(&dir,&zip,app.reference.data.clone(),Some(&app.planner)).unwrap();
    let restored=backup::prepare(&zip,false).unwrap().data;
    assert_eq!(pocket::selected(&restored),2);
    for key in ["compactNotes","compactWindow","compactLayouts"]{
        assert_eq!(restored["settings"][key],app.reference.data["settings"][key]);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn numeric_daily_plays_one_cue_per_change(){
    use crate::sounds::Cue::{Step,Task,Undo};
    let (mut app,dir)=isolated("daily-counter-sound");
    app.setup=None;
    app.page=2;
    let mut d=setup::fresh();
    d["items"]=serde_json::json!([{"id":"counter","title":"Delves","type":"daily",
        "useNumeric":true,"current":0,"target":2,"completed":false}]);
    d["soundEnabled"]=serde_json::json!(true);
    d["settings"]["nativeTaskSounds"]=serde_json::json!(true);
    app.store.start(&mut app.reference,d).unwrap();
    let _=sounds::take();
    let adjust=|app:&mut App,delta|{
        let _=app.task_update(tasks::Action::Adjust("counter".into(),delta));
        assert!(app.store.notice.is_empty(),"{}",app.store.notice);
        sounds::take()
    };
    assert!(adjust(&mut app,-1).is_empty());
    assert_eq!(adjust(&mut app,1),vec![Step]);
    assert_eq!(adjust(&mut app,-1),vec![Undo]);
    assert_eq!(adjust(&mut app,1),vec![Step]);
    assert_eq!(adjust(&mut app,1),vec![Task]);
    assert_eq!(adjust(&mut app,-1),vec![Undo]);
    let mut muted=app.reference.data.clone();
    muted["settings"]["nativeTaskSounds"]=serde_json::json!(false);
    app.store.commit(&mut app.reference,muted).unwrap();
    assert!(adjust(&mut app,-1).is_empty());
    assert_eq!(app.reference.data["items"][0]["current"],0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compact_checklist_edits_the_same_planner_and_filters_independently(){
    use pocket::Action as P;
    use checklist::Action as C;
    let (mut app,dir)=isolated("compact-todo");
    app.setup=None;app.page=0;
    app.path=Some(dir.join("planner.json"));
    app.planner=Planner::default();
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    assert_eq!(pocket::selected(&app.reference.data),4);
    for m in [
        Msg::Pocket(P::Enter(None,false)),Msg::Pocket(P::ShowCompleted(1,true)),
        Msg::Pocket(P::ShowCompleted(5,true)),Msg::Draft("Writs".into()),Msg::Add,
        Msg::RenameTask(0),Msg::TaskTitle("Daily writs".into()),Msg::Personal(0,C::Add),
        Msg::Personal(0,C::Title(0,"Alchemy".into())),Msg::Personal(0,C::Due("2035-01-03 08:00".into())),
        Msg::SaveTaskTitle,Msg::Personal(0,C::Check(0,true))
    ]{let _=app.update(m);}
    assert!(app.pocket.completed[1] && !app.pocket.completed[5]);
    let saved=Planner::load(app.path.as_ref().unwrap()).unwrap();
    assert_eq!(saved.tasks[0].title,"Daily writs");
    assert_eq!(saved.tasks[0].due,"2035-01-03 08:00");
    assert!(saved.tasks[0].done && saved.tasks[0].steps[0].done);
    for m in [Msg::Pocket(P::ShowCompleted(5,true)),Msg::Check(0,false),Msg::RenameTask(0),
        Msg::TaskTitle("Discard".into()),Msg::CancelTaskTitle]{let _=app.update(m);}
    assert!(!app.planner.tasks[0].done);
    assert_eq!(app.planner.tasks[0].title,"Daily writs");
    for m in [Msg::RenameTask(0),Msg::Remove(Some(0)),Msg::Delete]{let _=app.update(m);}
    assert!(Planner::load(app.path.as_ref().unwrap()).unwrap().tasks.is_empty());
    assert!(app.pocket.full.is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn player_art_saves_per_character_and_survives_backup(){
    use player_art::Action::*;
    use serde_json::json;
    let (mut app,dir)=isolated("player-art");
    app.setup=None;
    app.page=16;
    let mut data=setup::fresh();
    data["characters"]=json!([{"id":"a","name":"Dabs"},{"id":"b","name":"Other"}]);
    data["playerBuilds"]=json!([{"id":"one","characterId":"a","name":"Test","weapons":[{"type":"Frost Staff"}]}]);
    let before=data["playerBuilds"].clone();
    app.store.start(&mut app.reference,data).unwrap();
    for a in [Edit("a".into()),Set("race","Argonian".into()),Set("look","Female".into()),Save,
        Edit("a".into()),Set("weapon","Bow".into()),Cancel]{
        app.player_art_update(a).unwrap();
    }
    let d=&app.reference.data;
    assert_eq!(d["playerBuilds"],before);
    let v=&d["characters"][0]["playerBanner"];
    assert!(d["characters"][1]["playerBanner"].is_null());
    assert_eq!(player_art::selection(v,&d["playerBuilds"][0]),Some((0,1,0,0)));
    assert!(app.player_art.get(v,&d["playerBuilds"][0]).is_some());
    let zip=dir.join("hero.zip");
    backup::export(&dir,&zip,d.clone(),Some(&app.planner)).unwrap();
    let restored=backup::prepare(&zip,false).unwrap().data;
    assert_eq!(&restored["characters"][0]["playerBanner"],v);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn adventure_entries_survive_source_removal_and_backup(){
    use adventures::Action as A;
    use serde_json::json;
    let (mut app,dir)=isolated("adventure-recap");
    app.setup=None;app.page=0;
    let mut d=setup::fresh();
    let notes=d["notes"].clone();
    let stamp="2026-12-31T15:00:00Z";
    let photo=companions::banner::import(include_bytes!("../assets/blackwood.webp")).unwrap();
    d["playSessions"]=json!({"history":[{"name":"Blackwood","finished":stamp,"zone":"Blackwood","photo":photo,
        "party":["Dabs-the-Rosin","Sharp-as-Night","Glacial Guardian","Frost Mage"],"notes":"First impressions",
        "seconds":450,"steps":[{"kind":"Companion test","title":"Sharpfang","report":"r","done":true}]}]});
    app.store.start(&mut app.reference,d).unwrap();
    app.play.open=true;
    for a in [A::FromSession(stamp.into()),A::Field("title","Day with Sharp".into()),A::Save]{
        let _=app.update(Msg::Adventure(a));
    }
    assert_eq!(app.page,18,"{}",app.store.notice);
    let entry=&app.reference.data["adventures"][0];
    assert_eq!(entry["title"],"Day with Sharp","{}",app.store.notice);
    assert_eq!(entry["notes"],"First impressions");
    assert_eq!(entry["companionName"],"Sharp-as-Night");
    assert_eq!(entry["activities"][0]["report"],"r");
    assert_eq!(adventures::photos(&app.reference.data,entry),vec![photo.as_str()]);
    let _=app.update(Msg::Adventure(A::Recap(stamp.into())));
    assert_eq!(app.play.recap,Some(0));
    let _=app.update(Msg::Adventure(A::FromSession(stamp.into())));
    assert!(app.adventures.draft.is_none() && app.adventures.detail.is_some());
    let _=app.update(Msg::Adventure(A::Recap(stamp.into())));
    for a in [session::Action::AskDelete(0),session::Action::DeleteSession]{let _=app.update(Msg::Session(a));}
    assert!(adventures::history(&app.reference.data).is_empty());
    let zip=dir.join("adventure.zip");
    backup::export(&dir,&zip,app.reference.data.clone(),Some(&app.planner)).unwrap();
    let restored=backup::prepare(&zip,false).unwrap().data;
    assert_eq!(restored["adventures"],app.reference.data["adventures"]);
    assert_eq!(adventures::photos(&restored,&restored["adventures"][0]),vec![photo.as_str()]);
    assert_eq!(app.reference.data["notes"],notes);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standalone_adventure_edit_and_delete_require_explicit_save_and_confirmation(){
    use adventures::Action::*;
    let (mut app,dir)=isolated("adventure-entry");
    app.setup=None;app.page=18;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    for a in [New,Field("title","Walk".into()),Field("date","2026-02-30".into()),Save]{
        let _=app.update(Msg::Adventure(a));
    }
    assert!(app.adventures.draft.is_some());
    let _=app.update(Msg::Page(12));assert_eq!(app.page,18);
    for a in [Field("date","2026-12-31".into()),Field("category","Exploration".into()),Save,Edit,Field("title","Lost".into()),Cancel,Ask(true),Ask(false),Delete]{
        let _=app.update(Msg::Adventure(a));
    }
    let e=&app.reference.data["adventures"][0];
    assert_eq!(e["title"],"Walk");
    assert!(adventures::matches(e,"exploration"));
    for a in [Ask(true),Delete]{let _=app.update(Msg::Adventure(a));}
    assert!(app.reference.rows("adventures").is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn collections_keep_stories_and_restore_without_rollback(){
    use adventures::Action::*;
    use recovery::Action as Bin;
    let (mut app,dir)=isolated("story-bin");
    app.setup=None;app.page=18;
    app.store.start(&mut app.reference,setup::fresh()).unwrap();
    for title in ["River","Forest"]{
        for a in [New,Field("title",title.into()),Field("category","Travel".into()),Save,Back]{
            let _=app.update(Msg::Adventure(a));
        }
    }
    for a in [Tab(3),Collection("Travel".into()),Manage(true),Rename("Blackwood".into()),ApplyName]{
        let _=app.update(Msg::Adventure(a));
    }
    assert_eq!(adventures::collections(&app.reference.data).get("Blackwood"),Some(&2));
    for a in [Manage(true),AskUngroup(true),Ungroup]{let _=app.update(Msg::Adventure(a));}
    assert!(adventures::collections(&app.reference.data).is_empty());
    let _=app.update(Msg::Page(0));
    for a in [Latest,Viewer(true)]{let _=app.update(Msg::Adventure(a));}
    assert!(app.adventures.viewer);
    let _=app.update(Msg::ExitDecision(false));
    assert!(!app.adventures.viewer);
    for a in [Ask(true),Delete]{let _=app.update(Msg::Adventure(a));}
    let key=app.reference.data[recovery::BIN][0]["deleted"].as_str().unwrap().to_string();
    let mut d=app.reference.data.clone();
    d["adventures"][0]["title"]="Later edit".into();
    app.store.commit(&mut app.reference,d).unwrap();
    let _=app.update(Msg::Page(13));
    app.recover_row(Bin::Select(key.clone(),true)).unwrap();
    app.recover_row(Bin::Cancel).unwrap();
    assert_eq!(app.reference.rows(recovery::BIN).len(),1);
    app.recover_row(Bin::Select(key,false)).unwrap();
    app.recover_row(Bin::Confirm).unwrap();
    assert_eq!(app.reference.data["adventures"][0]["title"],"Forest");
    assert_eq!(app.reference.data["adventures"][1]["title"],"Later edit");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn recovery_refuses_conflicts_expiry_and_failed_saves(){
    use recovery::Action::*;
    use serde_json::json;
    let (mut app,dir)=isolated("bin-conflict");
    app.setup=None;app.page=13;
    let mut d=setup::fresh();
    d["items"]=json!([{"id":"a","title":"Keep this"}]);
    recovery::keep(&mut d,"items",0,json!({"id":"a","title":"Older"})).unwrap();
    let key=d[recovery::BIN][0]["deleted"].as_str().unwrap().to_string();
    app.store.start(&mut app.reference,d.clone()).unwrap();
    app.recover_row(Select(key.clone(),false)).unwrap();
    assert!(app.recover_row(Confirm).is_err());
    app.recover_row(Select(key,true)).unwrap();
    let lock=app.store.lock().unwrap();
    assert!(app.recover_row(Confirm).is_err());
    drop(lock);
    assert_eq!(app.reference.data,d);
    d[recovery::BIN][0]["deleted"]=json!("2000-01-01T00:00:00Z");
    recovery::prune(&mut d);
    assert_eq!(d[recovery::BIN],json!([]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rc_character_recovery_preserves_links_and_edits(){
    use serde_json::json;
    let (mut a,dir)=isolated("rc-character");
    a.setup=None;
    let mut d=demo_builds();
    let files = dir.join("journal-v1/files");
    std::fs::create_dir_all(&files).unwrap();
    for (index, id) in [(0usize, "att_1"), (2, "att_2")] {
        std::fs::write(files.join(format!("{id}.log")), b"combat").unwrap();
        d["playerTests"][index]["attachments"] = json!([{"id":id,"nativeFile":true,"name":"Combat.log"}]);
    }
    d["items"]=json!([{"id":"daily","characterId":"a","title":"Writs"}]);
    d["nativeBuildRevisions"]=json!([{"owner":"","build":{"id":"ice","name":"Original"}}]);
    a.store.start(&mut a.reference,d.clone()).unwrap();
    let _=a.update(Msg::RemoveCharacter("a".into()));
    let _=a.update(Msg::ConfirmRemoval);
    let mut live=a.reference.data.clone();
    assert!(live.get("research").is_none(), "Deletion must preserve absent optional lists");
    assert_eq!(live[recovery::BIN][0]["kind"], "characters", "{}", a.store.notice);
    let key=live[recovery::BIN][0]["deleted"].as_str().unwrap().to_owned();
    live["companionTests"][0]["playerBuildId"]=json!("bow");
    live["characters"][0]["name"]=json!("Later name");
    a.store.commit(&mut a.reference,live).unwrap();
    a.page=13;
    a.recover_row(recovery::Action::Select(key,false)).unwrap();
    a.recover_row(recovery::Action::Confirm).unwrap();
    for k in ["items","playerBuilds","playerTests","nativeBuildRevisions"]{assert_eq!(a.reference.data[k],d[k],"{k}")}
    assert_eq!(a.reference.data["characters"][1]["name"],"Later name");
    assert_eq!(a.reference.data["companionTests"][0]["playerBuildId"],"bow");
    assert_eq!(a.reference.data["companionTests"][1]["playerBuildSnapshot"],d["companionTests"][1]["playerBuildSnapshot"]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rc_companion_build_and_test_return_together(){
    use companions::Action::*;
    let (mut a,dir)=isolated("rc-companion");
    a.setup=None;
    let mut d=demo_party();
    d["companionTests"][0]["attachments"]=serde_json::json!([]);
    a.store.start(&mut a.reference,d.clone()).unwrap();
    let _=a.update(Msg::Page(6));
    for m in [Open(4),Ask(Some(0)),Confirm]{let _=a.update(Msg::Companion(m));}
    let key=a.reference.data[recovery::BIN][0]["deleted"].as_str().unwrap().to_owned();
    a.page=13;
    a.recover_row(recovery::Action::Select(key,false)).unwrap();
    a.recover_row(recovery::Action::Confirm).unwrap();
    assert_eq!(a.reference.data["companions"][4],d["companions"][4]);
    assert_eq!(a.reference.data["companionTests"],d["companionTests"]);
    std::fs::remove_dir_all(dir).unwrap();
}
