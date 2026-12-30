use super::*;
use crate::companions::{Action::*, *};
use iced::widget::column;
use iced::widget::{horizontal_rule, Row};
use Msg::Companion as C;
const GAP: f32 = 14.;
pub(super) fn history_highlights(test: &Value, role: &str) -> Vec<(&'static str, String)> {
    let metrics = &test["measurements"];
    let role = role.to_lowercase();
    let mut fields = vec![
        ("damageDuration", "Kill time", "s"),
        ("deaths", "Deaths", ""),
        ("lowestHealth", "Lowest health", "%"),
        ("lostAggro", "Aggro lost", ""),
        ("emergencyHeals", "Emergency heals", ""),
        ("defensiveUptime", "Defense uptime", "%"),
        ("dps", "DPS", ""),
        ("hps", "HPS", ""),
        ("damage", "Damage", ""),
        ("healing", "Healing", ""),
        ("damageTaken", "Damage taken", ""),
        ("survivalDuration", "Survival", "s"),
        ("overhealing", "Overhealing", "%"),
        ("positioning", "Positioning", ""),
        ("abilityUsage", "Ability use", ""),
        ("commandResponse", "Commands", ""),
        ("hazardResponse", "Hazards", ""),
        ("fluidity", "Fluidity", "/10"),
        ("reliability", "Reliability", "/10"),
    ];
    if role.contains("heal") {
        fields.sort_by_key(|(k, _, _)| !matches!(*k, "hps" | "healing" | "overhealing"));
    } else if role.contains("dps") || role.contains("damage") {
        fields.sort_by_key(|(k, _, _)| !matches!(*k, "damageDuration" | "dps" | "damage"));
    }
    fields.into_iter().filter_map(|(key, label, suffix)| {
        let entry = &metrics[key];
        let value = entry.get("value").unwrap_or(entry);
        let mut display = match value {
            Value::Number(n) => n.to_string(),
            Value::String(s) if !s.trim().is_empty() => s.trim().to_owned(),
            _ => return None,
        };
        if suffix == "s" {
            if let Ok(seconds) = display.parse::<u64>() {
                return Some((label, format!("{}:{:02}", seconds / 60, seconds % 60)));
            }
        }
        if !display.ends_with(suffix) {
            display.push_str(suffix);
        }
        Some((label, display))
    }).take(4).collect()
}

#[test]
fn history_preserves_zeroes_and_formats_legacy_and_snapshot_values() {
    let test = serde_json::json!({"measurements":{
        "deaths":{"value":0,"unit":"count"}, "lowestHealth":0,
        "fluidity":{"value":"8","unit":"1–10"}, "reliability":10,
        "dps":7500, "hps":5408, "lostAggro":""
    }});
    let tank = history_highlights(&test, "Tank");
    assert_eq!(tank.len(), 4);
    assert_eq!(tank[0].1, "0");
    assert_eq!(tank[1].1, "0%");
    assert_eq!(history_highlights(&test, "Healer")[0].0, "HPS");
    let short = serde_json::json!({"measurements":{"fluidity":8,"damageDuration":420}});
    assert_eq!(history_highlights(&short, ""), vec![("Kill time", "7:00".to_owned()), ("Fluidity", "8/10".to_owned())]);
    assert!(history_highlights(&Value::Null, "").is_empty());
}

fn grid(width: f32) -> (usize, f32) {
    let available = width - SIDEBAR - 2. * f32::from(CONTENT_PADDING);
    let columns = (((available + GAP) / (350. + GAP)).floor() as usize).clamp(2, 4);
    (columns, (available + GAP) / columns as f32 - GAP)
}
fn btn(title: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(title).size(crate::typography::px(15)))
        .padding([7, 11])
        .on_press(C(a))
        .into()
}
fn link(title: &'static str, a: Action) -> El<'static> {
    if matches!(
        title,
        "Favorite"
            | "Unfavorite"
            | "Duplicate"
            | "Delete"
            | "Compare"
            | "View details"
            | "Hide details"
            | "Set active"
    ) {
        return card_action(title, C(a));
    }
    crate::keys::button(crate::typography::button_text(title).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(C(a))
        .into()
}
fn danger(title: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(title).size(crate::typography::px(15)))
        .style(button::danger)
        .on_press(C(a))
        .into()
}
pub(super) fn tone(t: &str) -> Color {
    match t {
        "Tank" => iced::color!(0x9bc9f0),
        "Healer" => iced::color!(0x9de0b3),
        "DPS" => iced::color!(0xf0a29a),
        "Support DPS" => iced::color!(0xc9a9ed),
        "Support Healer" => iced::color!(0x91ded9),
        "Hybrid" => iced::color!(0xe8c77e),
        "Normal" => iced::color!(0xe6e2d6),
        "Fine" => iced::color!(0x8fd18f),
        "Superior" => iced::color!(0x79b0ff),
        "Epic" => iced::color!(0xc79bff),
        "Legendary" => iced::color!(0xe6b84f),
        "Mythic" => iced::color!(0xff8c00),
        _ => MUTED,
    }
}
fn show(t: &str) -> &str {
    if t.is_empty() {
        "—"
    } else {
        t
    }
}
fn badge(title: &str, t: &str) -> El<'static> {
    let color = tone(t);
    container(
        crate::typography::label(format!("{title}  {}", show(t)))
            .size(crate::typography::px(13))
            .style(crate::appearance::paint(color)),
    )
    .padding([4, 7])
    .style(move |theme| surface(theme, BG, Color { a: 0.45, ..color }))
    .into()
}
pub(super) fn face(c: &Value, photo: Option<&image::Handle>, size: f32) -> El<'static> {
    let builtin = if photo.is_none() {crate::companions::banner::portrait(c)} else {None};
    let inside: El = if let Some(p) = photo.or(builtin.as_ref()) {
        image(p.clone())
            .width(size)
            .height(size)
            .content_fit(iced::ContentFit::Cover)
            .into()
    } else {
        crate::typography::label(
            val(c, "name")
                .split([' ', '-'])
                .filter_map(|s| s.chars().next())
                .take(2)
                .collect::<String>()
                .to_uppercase(),
        )
        .size(size * 0.34)
        .font(crate::typography::HEADING)
        .style(crate::appearance::paint(GOLD))
        .into()
    };
    let round=photo.is_none();
    container(inside).center(size).padding(2)
        .style(move |theme| {
            let mut style=surface(theme,BG,GOLD);
            if round {style.border.radius=(size/2.).into();}
            style
        })
        .into()
}
fn dropdown<'a>(v: &str, options: &[&str], handler: impl Fn(String) -> Action + 'a) -> El<'a> {
    let mut opts: Vec<String> = options.iter().map(|x| x.to_string()).collect();
    if !opts.iter().any(|x| x == v) {
        opts.push(v.to_string())
    }
    crate::keys::picker(opts, Some(v.to_string()), move |x| C(handler(x)))
        .width(Fill)
        .text_size(14)
        .padding(8)
        .into()
}
fn input<'a>(d: &'a Value, k: &'static str, title: &'static str) -> El<'a> {
    column![
        label(title),
        text_input(title, val(d, k))
            .on_input(move |v| C(Field(k.into(), v)))
            .size(crate::typography::px(15))
            .padding(9)
    ]
    .spacing(5)
    .width(Fill)
    .into()
}
fn select(k: String, v: &str, options: &[&str]) -> El<'static> {
    let mut list = vec!["—"];
    list.extend(options);
    dropdown(show(v), &list, move |v| {
        Field(k.clone(), if v == "—" { String::new() } else { v })
    })
}
fn choice(d: &Value, k: &'static str, title: &'static str, opts: &[&str]) -> El<'static> {
    column![label(title), select(k.into(), val(d, k), opts)]
        .spacing(5)
        .width(Fill)
        .into()
}
fn info(title: &str, v: &str) -> El<'static> {
    column![
        crate::typography::label(title.to_owned())
            .style(crate::appearance::paint(MUTED))
            .size(crate::typography::px(13)),
        crate::typography::label(show(v).to_owned()).size(crate::typography::px(16))
    ]
    .spacing(3)
    .width(Fill)
    .into()
}
fn actions() -> El<'static> {
    row![
        btn("Cancel", Cancel),
        horizontal_space(),
        btn("Save changes", Save)
    ]
    .align_y(Alignment::Center)
    .into()
}
fn banner_editor(st: &State) -> El<'static> {
    use crate::typography::{label as text, px};
    let c = &st.draft;
    let mut options = vec!["Automatic", "Custom", "Minimal"];
    if banner::has_art(c) {
        options.extend(banner::fixed_modes());
    }
    let mut body = column![
        widget_heading("Dashboard banner"),
        row![
            dropdown(banner::mode(c), &options, |s| Field("bannerMode".into(), s)),
            btn("Choose image", ChooseBanner),
            link("Restore defaults", ClearBanner)
        ].align_y(Alignment::Center).spacing(10)
    ].spacing(10);
    if let Some(handle) = st.banners.get(c) {
        body = body.push(container(image(handle).width(Fill).height(180)
            .content_fit(iced::ContentFit::Contain)).width(Fill));
        if banner::mode(c) == "Custom" {
            let values = banner::crop(c);
            for (i, title) in ["Zoom", "Horizontal", "Vertical"].into_iter().enumerate() {
                let range = if i == 0 { 100..=300 } else { 0..=100 };
                body = body.push(row![
                    text(title).width(112),
                    iced::widget::slider(range, values[i], move |v| C(CropBanner(i, v))),
                    text(format!("{}%", values[i])).width(64)
                ].spacing(10).align_y(Alignment::Center));
            }
        }
    }
    let hint = match banner::mode(c) {
        "Minimal" => "Show the portrait and live details without a banner.",
        "Custom" if st.banners.get(c).is_none() => "Choose a PNG, JPEG or WebP under 25 MiB to preview your banner.",
        "Custom" => "The cropped preview follows your adjustments. The image stays in your workspace and its backups.",
        "Automatic" => "Artwork follows the active weapon when available. Otherwise the dashboard shows the portrait and details.",
        _ => "Keep this artwork when the active build changes. Statistics still follow the build.",
    };
    body = body.push(text(hint).size(px(14)).style(appearance::paint(MUTED)));
    if !val(c, "bannerJpeg").is_empty() {
        body = body.push(text("Restore defaults removes the saved banner image when you save.").size(px(14)));
    }
    body.into()
}

fn profile_fields(c: &Value) -> El<'_> {
    let levels = (1..=20).map(|n| n.to_string()).collect::<Vec<_>>();
    column![
        row![
            input(c, "name", "Name *"),
            input(c, "className", "Class / archetype")
        ]
        .spacing(12),
        row![
            choice(
                c,
                "level",
                "Level",
                &levels.iter().map(String::as_str).collect::<Vec<_>>()
            ),
            choice(
                c,
                "rapport",
                "Rapport",
                &[
                    "Disdainful",
                    "Irritated",
                    "Wary",
                    "Cordial",
                    "Friendly",
                    "Close",
                    "Allied",
                    "Companion"
                ]
            ),
            choice(
                c,
                "questProgress",
                "Quest progression",
                &["Not Started", "In Progress", "Completed"]
            )
        ]
        .spacing(12),
        row![
            choice(c, "role", "Primary role", &ROLES),
            choice(
                c,
                "keepsake",
                "Keepsake",
                &["Locked", "In progress", "Unlocked"]
            ),
            choice(
                c,
                "weapon",
                "Weapon without active build",
                &[
                    "One-Handed & Shield",
                    "Dual Wield",
                    "Two-Handed",
                    "Bow",
                    "Flame Staff",
                    "Frost Staff",
                    "Lightning Staff",
                    "Restoration Staff"
                ]
            )
        ]
        .spacing(12),
        input(c, "notes", "Notes")
    ]
    .spacing(14)
    .into()
}
fn gear(v: &Value, index: usize) -> El<'static> {
    let armor = index < 7;
    let quality = val(v, "quality");
    let mut fields = row![crate::typography::label(SLOTS[index])
        .size(crate::typography::px(15))
        .width(86)
        .style(crate::appearance::paint(if quality.is_empty() {
            INK
        } else {
            tone(quality)
        }))]
    .spacing(8)
    .align_y(Alignment::Center);
    if armor {
        fields = fields.push(select(
            format!("/armor/{index}/weight"),
            val(v, "weight"),
            &["Light", "Medium", "Heavy"],
        ))
    }
    fields
        .push(select(
            format!("/armor/{index}/trait"),
            val(v, "trait"),
            &TRAITS,
        ))
        .push(select(
            format!("/armor/{index}/quality"),
            quality,
            &QUALITIES,
        ))
        .into()
}
fn editor(b: &Value) -> El<'_> {
    let mut armor = column![label("ARMOR    /    Weight, trait and quality")].spacing(8);
    let mut jewels = column![label("JEWELRY    /    Trait and quality")].spacing(8);
    for i in 0..10 {
        let item = gear(&b["armor"][i], i);
        if i < 7 {
            armor = armor.push(item)
        } else {
            jewels = jewels.push(item)
        }
    }
    let mut skills = column![label("SKILLS & ULTIMATE")].spacing(10);
    for i in (0..6).step_by(2) {
        let mut line = Row::new().spacing(10);
        for j in i..i + 2 {
            let title = if j == 5 {
                "Ultimate".into()
            } else {
                format!("Skill {}", j + 1)
            };
            line = line.push(
                column![
                    crate::typography::label(title.clone())
                        .style(crate::appearance::paint(if j == 5 { GOLD } else { MUTED }))
                        .size(crate::typography::px(14)),
                    text_input(&title, b["skills"][j].as_str().unwrap_or(""))
                        .padding(8)
                        .on_input(move |v| C(Field(format!("/skills/{j}"), v)))
                ]
                .width(Fill)
                .spacing(4),
            )
        }
        skills = skills.push(line)
    }
    column![
        actions(),
        card(
            column![
                row![
                    input(b, "name", "Build name *"),
                    choice(b, "role", "Intended role", &ROLES),
                    choice(
                        b,
                        "status",
                        "Status",
                        &["Experimental", "Tested", "Finalized"]
                    )
                ]
                .spacing(10),
                row![
                    choice(b, "weapon", "Weapon", &WEAPONS),
                    choice(b, "weaponTrait", "Weapon trait", &TRAITS),
                    choice(b, "weaponQuality", "Weapon quality", &QUALITIES)
                ]
                .spacing(10),
                if ONE_HAND.contains(&val(b, "weapon")) {
                    row![
                        choice(b, "weapon2", "Weapon 2 (optional)", &ONE_HAND),
                        choice(b, "weapon2Trait", "Weapon 2 trait", &TRAITS),
                        choice(b, "weapon2Quality", "Weapon 2 quality", &QUALITIES)
                    ]
                    .spacing(10)
                } else {
                    row![]
                }
            ]
            .spacing(16)
        ),
        card(armor),
        card(jewels),
        card(skills),
        card(
            column![
                input(b, "priorities", "Combat priorities"),
                input(b, "strengths", "Strengths"),
                input(b, "limitations", "Limitations"),
                input(b, "notes", "Build notes")
            ]
            .spacing(12)
        ),
        actions()
    ]
    .spacing(14)
    .into()
}
fn attributes(b: &Value) -> Vec<(String, String, Color)> {
    let mut fields = Vec::new();
    for (k, t) in [
        ("role", "Role"),
        ("status", "Status"),
        ("weapon", "Weapon"),
        ("weaponTrait", "Weapon trait"),
        ("weaponQuality", "Weapon quality"),
    ] {
        let v = if k == "weaponTrait" { trait_label(val(b,k)) } else { val(b,k) };
        fields.push((
            t.to_owned(),
            show(v).to_owned(),
            if k == "role" || k == "weaponQuality" {
                tone(v)
            } else {
                INK
            },
        ))
    }
    for (i, slot) in SLOTS.iter().enumerate() {
        let v = &b["armor"][i];
        let q = val(v, "quality");
        let line = [val(v, "weight"), trait_label(val(v, "trait")), q]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        fields.push((slot.to_string(), show(&line).to_string(), tone(q)))
    }
    for i in 0..6 {
        fields.push((
            if i < 5 {
                format!("Skill {}", i + 1)
            } else {
                "Ultimate".into()
            },
            show(b["skills"][i].as_str().unwrap_or("")).into(),
            if i == 5 { GOLD } else { INK },
        ))
    }
    for (k, t) in [
        ("priorities", "Priorities"),
        ("strengths", "Strengths"),
        ("limitations", "Limitations"),
        ("notes", "Notes"),
    ] {
        fields.push((t.to_string(), show(val(b, k)).into(), INK))
    }
    for (k, l) in [
        ("weapon2", "Weapon 2"),
        ("weapon2Trait", "Weapon 2 trait"),
        ("weapon2Quality", "Weapon 2 quality"),
    ] {
        fields.push((
            l.into(),
            show(if k == "weapon2Trait" { trait_label(val(b,k)) } else { val(b,k) }).into(),
            tone(val(b, "weapon2Quality")),
        ));
    }
    fields
}
fn build_overview<'a>(b: &Value, width: f32) -> El<'a> {
    let fields = attributes(b);
    let section = |title: &'static str, indices: &[usize]| {
        let mut col = column![label(title)].width(Fill).spacing(7);
        for &i in indices {
            let (name, value, color) = &fields[i];
            if i >= 25 && value == "—" {
                continue;
            }
            col = col.push(
                column![
                    crate::typography::label(name.clone())
                        .size(crate::typography::px(13))
                        .style(crate::appearance::paint(MUTED)),
                    crate::typography::label(value.clone())
                        .size(crate::typography::px(15))
                        .style(crate::appearance::paint(*color))
                ]
                .spacing(2),
            )
        }
        col
    };
    let armor = section("Armor", &[5, 6, 7, 8, 9, 10, 11]);
    let other = section("Weapon & jewelry", &[2, 3, 4, 25, 26, 27, 12, 13, 14]);
    let skills = section("Skills", &[15, 16, 17, 18, 19, 20]);
    let mut layout = column![horizontal_rule(1)].spacing(12);
    let summary = trait_summary(b);
    if !summary.is_empty() {
        layout = layout.push(crate::typography::label(format!("Traits   ·   {summary}")));
    }
    if width >= 1140. {
        layout = layout.push(row![armor, other, skills].spacing(18));
    } else {
        layout = layout.push(row![armor, other].spacing(18)).push(
            row![
                section("Skills", &[15, 16, 17]),
                section("Skills & ultimate", &[18, 19, 20])
            ]
            .spacing(18),
        );
    }
    let mut notes = Column::new()
        .width(Fill)
        .spacing(6)
        .align_x(Alignment::Center);
    for (title, value, _) in &fields[21..25] {
        if !value.is_empty() && value != "—" {
            notes = notes
                .push(
                    crate::typography::label(title.clone())
                        .style(crate::appearance::paint(GOLD))
                        .size(crate::typography::px(14)),
                )
                .push(crate::typography::label(value.clone()).width(Fill).align_x(Alignment::Center));
        }
    }
    layout.push(horizontal_rule(1)).push(notes).into()
}
fn table<'a>(a: &Value, b: Option<&Value>) -> El<'a> {
    let mut list = Column::new().spacing(8);
    let other = b.map(attributes);
    for (i, (name, v, color)) in attributes(a).into_iter().enumerate() {
        if v == "—" && (b.is_none() || (i >= 25 && other.as_ref().is_some_and(|o| o[i].1 == "—")))
        {
            continue;
        }
        let mut r = row![
            crate::typography::label(name)
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED))
                .width(124),
            crate::typography::label(v)
                .size(crate::typography::px(15))
                .style(crate::appearance::paint(color))
                .width(Fill)
        ]
        .spacing(10);
        if let Some(right) = &other {
            r = r.push(
                crate::typography::label(right[i].1.clone())
                    .style(crate::appearance::paint(right[i].2))
                    .width(Fill)
                    .size(crate::typography::px(15)),
            )
        }
        list = list.push(r).push(horizontal_rule(1))
    }
    list.into()
}
impl App {
    pub(super) fn companion_view(&self) -> El<'_> {
        let st = &self.companions;
        let data = &self.reference.data;
        let c = &data["companions"][st.index];
        match st.screen {
            Screen::Roster => self.roster(),
            Screen::Profile => self.profile(c),
            Screen::Build => column![
                crate::typography::label(format!(
                    "{}   /   {}",
                    val(c, "name"),
                    if st.build.is_some() {
                        "Edit build"
                    } else {
                        "New build"
                    }
                ))
                .size(crate::typography::px(22))
                .style(crate::appearance::paint(SAGE)),
                editor(&st.draft)
            ]
            .spacing(12)
            .into(),
            Screen::Identity => card(
                column![
                    crate::typography::label(if st.adding {
                        "New companion"
                    } else {
                        "Edit companion"
                    })
                    .style(crate::appearance::paint(SAGE))
                    .size(crate::typography::px(21)),
                    row![
                        face(&st.draft, st.preview.as_ref(), 84.),
                        column![
                            row![
                                btn("Choose portrait", Portrait),
                                link("Remove photo", ClearPhoto)
                            ]
                            .spacing(6),
                            crate::typography::label("PNG, JPEG or WebP   •   Up to 25 MiB")
                                .size(crate::typography::px(14))
                                .style(crate::appearance::paint(MUTED))
                        ]
                        .spacing(8)
                    ]
                    .align_y(Alignment::Center)
                    .spacing(16),
                    banner_editor(st),
                    profile_fields(&st.draft),
                    actions()
                ]
                .spacing(18),
            ),
            Screen::Compare => self.comparison(),
            Screen::Delete => {
                let b = st.build.map(|i| &c["builds"][i]);
                let tests = rows(data, "companionTests")
                    .iter()
                    .filter(|t| linked(t, c, b))
                    .collect::<Vec<_>>();
                let files: usize = tests.iter().map(|t| rows(t, "attachments").len()).sum();
                card(column![crate::typography::label(format!("Delete {}?",val(b.unwrap_or(c),"name"))).size(crate::typography::px(23)).style(crate::appearance::paint(GOLD)),
crate::typography::label(format!("This removes {} build(s), {} linked test(s) and {files} attachment reference(s) from the native workspace.",if b.is_some(){1}else{rows(c,"builds").len()},tests.len())),
crate::typography::label("The original files stay untouched. This replaces your previous recovery copy.").style(crate::appearance::paint(MUTED)),
row![btn("Cancel",Cancel),danger(if b.is_some(){"Delete build"}else{"Delete companion"},Confirm)].spacing(16)].spacing(16))
            }
        }
    }
    fn roster(&self) -> El<'_> {
        let st = &self.companions;
        let data = &self.reference.data;
        let cs = rows(data, "companions");
        let list = st.filtered(data);
        let [q, role, mode, sort, keepsake] = &st.filters;
        let mut roles = vec!["All roles"];
        roles.extend(ROLES);
        let manual = (sort.is_empty() || sort == "Manual") && list.len() == cs.len();
        let mut body = column![
            row![
                crate::typography::label(format!("{} of {} companions", list.len(), cs.len()))
                    .style(crate::appearance::paint(MUTED)),
                horizontal_space(),
                crate::keys::button(crate::typography::button_text("Compare builds"))
                    .padding([7, 11])
                    .style(button::primary)
                    .on_press_maybe((choices(data).len() > 1).then_some(C(Compare(None)))),
                btn("Add companion", Identity(true))
            ]
            .align_y(Alignment::Center)
            .spacing(10),
            row![
                text_input("Search companions, weapons or builds…", q)
                    .padding(9)
                    .on_input(|s| C(Filter(0, s))),
                crate::keys::checkbox("Favorites only", st.favorites).on_toggle(|v| C(Favorites(v)))
            ]
            .align_y(Alignment::Center)
            .spacing(12),
            row![
                dropdown(if role.is_empty() { roles[0] } else { role }, &roles, |v| {
                    Filter(1, v)
                }),
                dropdown(
                    if mode.is_empty() { FILTER[0] } else { mode },
                    &FILTER,
                    |v| Filter(2, v)
                ),
                dropdown(
                    if keepsake.is_empty() {
                        "All keepsakes"
                    } else {
                        keepsake
                    },
                    &[
                        "All keepsakes",
                        "Locked",
                        "In progress",
                        "Unlocked",
                        "Unset"
                    ],
                    |v| Filter(4, v)
                ),
                dropdown(if sort.is_empty() { SORT[0] } else { sort }, &SORT, |v| {
                    Filter(3, v)
                })
            ]
            .spacing(10)
        ]
        .spacing(14);
        if list.is_empty() {
            body = body.push("No matching companions.")
        }
        let (columns, card_width) = grid(self.window_width);
        for chunk in list.chunks(columns) {
            let mut line = Row::new().spacing(GAP);
            for &i in chunk {
                let c = &cs[i];
                let a = active(c);
                let w = current_weapon(c);
                let mut foot = row![
                    btn("Profile", Open(i)),
                    link(
                        if c["favorite"] == true {
                            "Unfavorite"
                        } else {
                            "Favorite"
                        },
                        Favorite(i)
                    ),
                    horizontal_space()
                ]
                .spacing(6)
                .align_y(Alignment::Center);
                if manual {
                    let hint = if self.comp_drag == Some(i) {
                        "Moving…"
                    } else if self.comp_target == Some(i) {
                        "Drop here"
                    } else if card_width < 350. {
                        "Drag"
                    } else {
                        "Drag to move"
                    };
                    foot = foot.push(crate::typography::label(hint).size(crate::typography::px(14)).style(crate::appearance::paint(SAGE)));
                }
                let mut summary = column![
                    crate::typography::label(val(c, "name"))
                        .size(crate::typography::px(20))
                        .style(crate::appearance::paint(if c["favorite"] == true {
                            GOLD
                        } else {
                            INK
                        })),
                    crate::typography::label(format!(
                        "{}   ·   Lv. {}",
                        show(val(c, "className")),
                        show(val(c, "level"))
                    ))
                    .style(crate::appearance::paint(MUTED))
                    .size(crate::typography::px(14)),
                    crate::typography::label(show(&w).to_owned())
                        .size(crate::typography::px(15))
                        .style(crate::appearance::paint(SAGE))
                ]
                .width(Fill)
                .spacing(4);
                if a.is_null() {
                    summary = summary.push(
                        crate::typography::label("No active build")
                            .style(crate::appearance::paint(MUTED))
                            .size(crate::typography::px(14)),
                    )
                } else {
                    summary = summary.push(crate::typography::label(val(a, "name")).size(crate::typography::px(14)))
                }
                let active_drag = self.comp_drag == Some(i) || self.comp_target == Some(i);
                let tile = container(
                    column![
                        row![face(c, st.photos.get(val(c, "id")), 66.), summary]
                            .spacing(12)
                            .align_y(Alignment::Center),
                        if card_width < 350. {
                            El::from(
                                column![
                                    badge("Primary", val(c, "role")),
                                    badge("Active", val(a, "role"))
                                ]
                                .spacing(5),
                            )
                        } else {
                            El::from(
                                row![
                                    badge("Primary", val(c, "role")),
                                    badge("Active", val(a, "role"))
                                ]
                                .spacing(6),
                            )
                        },
                        if card_width < 350. {
                            El::from(
                                column![
                                    row![
                                        info("Rapport", val(c, "rapport")),
                                        info("Quest", val(c, "questProgress"))
                                    ]
                                    .spacing(6),
                                    row![
                                        label("Keepsake"),
                                        crate::typography::label(show(val(c, "keepsake")).to_owned()).size(crate::typography::px(14))
                                    ]
                                    .spacing(9)
                                ]
                                .spacing(6),
                            )
                        } else {
                            El::from(
                                row![
                                    info("Rapport", val(c, "rapport")),
                                    info("Quest", val(c, "questProgress")),
                                    info("Keepsake", val(c, "keepsake"))
                                ]
                                .spacing(6),
                            )
                        },
                        horizontal_rule(1),
                        foot
                    ]
                    .spacing(11),
                )
                .width(Fill)
                .padding(16)
                .style(move |theme| surface(theme, PANEL, if active_drag { GOLD } else { EDGE }));
                let tile=find::context(tile,6,val(c,"id"),false);
                if manual {
                    let area = iced::widget::mouse_area(tile)
                        .on_press(Msg::CompStart(i))
                        .interaction(if self.comp_drag.is_some() {
                            iced::mouse::Interaction::Grabbing
                        } else {
                            iced::mouse::Interaction::Grab
                        });
                    line = line.push(if self.comp_drag.is_some() {
                        area.on_enter(Msg::CompEnter(i))
                            .on_exit(Msg::CompExit(i))
                            .on_release(Msg::CompEnd(Some(i)))
                    } else {
                        area
                    });
                } else {
                    line = line.push(tile)
                }
            }
            for _ in chunk.len()..columns {
                line = line.push(horizontal_space())
            }
            body = body.push(line)
        }
        body.into()
    }
    fn profile<'a>(&'a self, c: &'a Value) -> El<'a> {
        let st = &self.companions;
        let data = &self.reference.data;
        let a = active(c);
        let mut summary = column![
            row![
                face(c, st.photos.get(val(c, "id")), 94.),
                column![
                    heading(val(c, "name")),
                    crate::typography::label(format!(
                        "{}    •    Level {}",
                        show(val(c, "className")),
                        show(val(c, "level"))
                    ))
                    .style(crate::appearance::paint(MUTED)),
                    row![
                        badge("Primary", val(c, "role")),
                        badge("Active", val(a, "role"))
                    ]
                    .spacing(10)
                ]
                .spacing(8)
                .width(Fill)
            ]
            .align_y(Alignment::Center)
            .spacing(18),
            row![
                info("Current weapon", &current_weapon(c)),
                info("Rapport", val(c, "rapport")),
                info("Quest progression", val(c, "questProgress")),
                info("Keepsake", val(c, "keepsake"))
            ]
            .spacing(10)
        ]
        .spacing(14);
        if !val(c, "notes").is_empty() {
            summary = summary.push(crate::typography::label(val(c, "notes")))
        }
        let mut body = column![
            row![
                btn("Back to roster", Roster),
                horizontal_space(),
                link(
                    if c["favorite"] == true {
                        "Unfavorite"
                    } else {
                        "Favorite"
                    },
                    Favorite(st.index)
                ),
                btn("Edit profile", Identity(false)),
                link("Delete", Ask(None))
            ]
            .spacing(8),
            card(summary),
            row![
                crate::typography::label(format!("Saved builds   {}", rows(c, "builds").len()))
                    .size(crate::typography::px(22))
                    .style(crate::appearance::paint(GOLD)),
                horizontal_space(),
                btn("New build", Build(None))
            ]
            .align_y(Alignment::Center)
        ]
        .spacing(16);
        let tests = rows(data, "companionTests");
        for (j, b) in rows(c, "builds").iter().enumerate() {
            let selected = b["id"] == a["id"];
            let mut controls = row![btn("Edit", Build(Some(j))), link("Duplicate", Duplicate(j))]
                .spacing(5)
                .align_y(Alignment::Center);
            if !selected {
                controls = controls.push(link("Set active", Activate(j)))
            }
            if choices(data).len() > 1 {
                controls = controls.push(link("Compare", Compare(Some(j))))
            }
            controls = controls
                .push(super::version_view::history_button(val(c,"id"),val(b,"id")))
                .push(horizontal_space())
                .push(link("Delete", Ask(Some(j))));
            let count = tests.iter().filter(|t| linked(t, c, Some(b))).count();
            let open = st.expanded == Some(j);
            let mut block = column![
                row![
                    crate::typography::label(val(b, "name"))
                        .size(crate::typography::px(20))
                        .width(Fill)
                        .style(crate::appearance::paint(if selected { SAGE } else { INK })),
                    label(if selected { "ACTIVE" } else { "" }),
                    badge("Role", val(b, "role"))
                ]
                .align_y(Alignment::Center)
                .spacing(8),
                row![
                    crate::typography::label(show(&pair(b)).to_owned())
                        .style(crate::appearance::paint(tone(val(b, "weaponQuality")))),
                    crate::typography::label(show(val(b, "status"))).style(crate::appearance::paint(MUTED)),
                    crate::typography::label(format!(
                        "{count} {}",
                        if count == 1 { "test" } else { "tests" }
                    ))
                    .style(crate::appearance::paint(MUTED)),
                    horizontal_space(),
                    link(
                        if open { "Hide details" } else { "View details" },
                        History(j)
                    )
                ]
                .align_y(Alignment::Center)
                .spacing(10)
            ]
            .spacing(10);
            if open {
                block = block.push(build_overview(b, self.window_width));
                if rows(c, "builds").len() > 1 {
                    let mut order = row![label("Build order")]
                        .spacing(10)
                        .align_y(Alignment::Center);
                    if j > 0 {
                        order = order.push(link("Move up", Shift(j, j - 1)))
                    }
                    if j + 1 < rows(c, "builds").len() {
                        order = order.push(link("Move down", Shift(j, j + 1)))
                    }
                    block = block.push(order)
                }
            }
            body = body.push(card(block.push(controls.wrap())))
        }
        let mut history = tests
            .iter()
            .filter(|t| linked(t, c, None))
            .collect::<Vec<_>>();
        history.sort_by_key(|v| std::cmp::Reverse(val(v, "date")));
        body = body.push(
            crate::typography::label(format!("Testing history   {}", history.len()))
                .size(crate::typography::px(22))
                .style(crate::appearance::paint(GOLD)),
        );
        if let Ok(book)=crate::session::read(&self.reference.data){
            let id=val(c,"id");
            let mut links=Column::new().spacing(8);
            let mut count=0;
            for (i,p) in book.history.iter().enumerate().filter(|(_,p)|p.companion==id && !id.is_empty()){
                let names=crate::session::party(&self.reference.data,p);
                links=links.push(row![crate::typography::label(format!("{}   ·   {}   {}",p.finished.get(..10).unwrap_or(""),p.name,names[2])).width(Fill),
                    card_action("View recap",Msg::Session(crate::session::Action::HistoryFor(id.to_owned(),i)))].align_y(Alignment::Center));
                count+=1;
            }
            if count>0{body=body.push(card(column![widget_heading("Sessions together"),links].spacing(10)))}
        }
        for t in history {
            let name = val(&t["companionBuildSnapshot"], "name");
            let build = if name.is_empty() {
                rows(c, "builds")
                    .iter()
                    .find(|b| b["id"] == t["buildId"])
                    .map(|b| val(b, "name"))
                    .unwrap_or("Custom")
            } else {
                name
            };
            let target = val(t, "target").trim();
            let title = val(t, "title").trim();
            let heading = if title.is_empty() { target } else { title };
            let mut meta = vec![val(t, "date"), build];
            if !target.eq_ignore_ascii_case(heading) {
                meta.push(target);
            }
            meta.retain(|s| !s.trim().is_empty());
            let mut record = column![
                crate::typography::label(if heading.is_empty() { "Untitled encounter" } else { heading })
                    .style(crate::appearance::paint(SAGE))
                    .size(crate::typography::px(18)),
                crate::typography::label(meta.join("   •   "))
                    .style(crate::appearance::paint(MUTED))
            ].spacing(8);
            let role = val(&t["companionBuildSnapshot"], "role");
            let highlights = history_highlights(t, if role.is_empty() { build } else { role });
            if !highlights.is_empty() {
                let mut stats = Row::new().spacing(8).width(Fill);
                for (caption, result) in highlights {
                    stats = stats.push(
                        container(column![
                            crate::typography::label(caption)
                                .size(crate::typography::px(13))
                                .style(crate::appearance::paint(MUTED)),
                            crate::typography::label(result)
                                .size(crate::typography::px(18))
                                .style(crate::appearance::paint(GOLD))
                        ].spacing(3))
                        .padding(8)
                        .width(Fill)
                        .style(|theme| surface(theme, BG, EDGE)),
                    );
                }
                record = record.push(stats);
            }
            let support = &t["measurements"]["supportNotes"];
            let note = [val(t, "notes"), val(t, "observations"), val(support, "value"),
                        support.as_str().unwrap_or_default()]
                .into_iter().find(|s| !s.trim().is_empty());
            if let Some(note) = note {
                let compact = note.split_whitespace().collect::<Vec<_>>().join(" ");
                let mut preview = compact.chars().take(140).collect::<String>();
                if preview.len() < compact.len() {
                    preview.push('…');
                }
                record = record.push(crate::typography::label(preview).size(crate::typography::px(15)));
            }
            if let Some(i) = tests.iter().position(|x| std::ptr::eq(t, x)) {
                record = record.push(
                    crate::keys::button(crate::typography::button_text("View in journal"))
                        .on_press(Msg::ViewCompanionTest(i)),
                )
            }
            body = body.push(card(record))
        }
        body.into()
    }
    fn comparison(&self) -> El<'_> {
        let data = &self.reference.data;
        let pairs = choices(data);
        let names = pairs
            .iter()
            .enumerate()
            .map(|(n, (i, j))| {
                let c = &data["companions"][*i];
                format!(
                    "{}. {} / {}",
                    n + 1,
                    val(c, "name"),
                    val(&c["builds"][*j], "name")
                )
            })
            .collect::<Vec<_>>();
        let [left, right] = self.companions.pair;
        let get = |n: usize| {
            let (i, j) = pairs[n];
            &data["companions"][i]["builds"][j]
        };
        let pick = |side: usize, n: usize| {
            crate::keys::picker(names.clone(), Some(names[n].clone()), move |s: String| {
                C(Pick(
                    side,
                    s.split('.')
                        .next()
                        .and_then(|x| x.parse::<usize>().ok())
                        .unwrap_or(1)
                        - 1,
                ))
            })
            .width(Fill)
            .padding(10)
            .text_size(14)
        };
        column![
            row![
                btn("Back", Cancel),
                crate::typography::label("Compare builds")
                    .style(crate::appearance::paint(GOLD))
                    .size(crate::typography::px(22))
            ]
            .align_y(Alignment::Center)
            .spacing(18),
            card(
                column![
                    row![pick(0, left), pick(1, right)].spacing(10),
                    row![
                        crate::typography::label("Build")
                            .width(124)
                            .style(crate::appearance::paint(GOLD)),
                        crate::typography::label(names[left].clone())
                            .width(Fill)
                            .style(crate::appearance::paint(SAGE)),
                        crate::typography::label(names[right].clone())
                            .width(Fill)
                            .style(crate::appearance::paint(SAGE))
                    ]
                    .spacing(10),
                    table(get(left), Some(get(right)))
                ]
                .spacing(16)
            )
        ]
        .spacing(14)
        .into()
    }
}

#[test]
fn trait_display_preserves_original() {
    for name in TRAITS {
        let raw=name.to_ascii_uppercase();
        let v=serde_json::json!({"weaponTrait":raw,"weapon2Trait":raw,
            "armor":vec![serde_json::json!({"trait":raw});10]});
        let attrs=attributes(&v);
        for index in [3,5,6,7,8,9,10,11,12,13,14,26] {assert_eq!(attrs[index].1,name);}
        assert_eq!(v["armor"][0]["trait"],raw);
    }
}
#[test]
fn grid_breakpoints() {
    for (w, n) in [
        (900., 2),
        (1383., 2),
        (1384., 3),
        (1440., 3),
        (1747., 3),
        (1748., 4),
        (1912., 4),
        (3840., 4),
    ] {
        let (count, width) = grid(w);
        assert_eq!(count, n);
        assert!(width >= 290.);
    }
}
