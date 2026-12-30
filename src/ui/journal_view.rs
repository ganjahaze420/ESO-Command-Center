mod analytics;
use super::*;
use crate::journal::{Action::*, *};
use crate::notes::files::Preview;
use iced::widget::column;
use iced::widget::text_editor;
use Msg::Journal as j;
fn btn(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t))
        .on_press(j(a))
        .padding([8, 14])
        .into()
}
fn link(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t))
        .on_press(j(a))
        .style(button::text)
        .into()
}
fn cap(s: impl Into<String>) -> iced::widget::Text<'static> {
    crate::typography::label(s.into())
        .size(crate::typography::px(14))
        .style(crate::appearance::paint(GOLD))
}
fn sub(s: impl Into<String>) -> iced::widget::Text<'static> {
    crate::typography::label(s.into())
        .size(crate::typography::px(24)).font(crate::typography::HEADING)
        .style(crate::appearance::paint(INK))
}
fn entry(label: &str, x: &str, cb: impl Fn(String) -> Action + 'static) -> El<'static> {
    column![
        cap(label),
        text_input("", x).on_input(move |x| j(cb(x))).padding(10)
    ]
    .spacing(5)
    .width(Fill)
    .into()
}
fn test_progress(steps: [&'static str; 4], current: u8, wide: bool) -> El<'static> {
    use crate::typography::{label as text, px};
    let mut bar = iced::widget::Row::new().spacing(5);
    for (i, name) in steps.into_iter().enumerate() {
        let number = i as u8 + 1;
        let completed = number < current;
        let active = number == current;
        let tint = if completed { SAGE } else if active { GOLD } else { MUTED };
        let mark = if completed { "✓".to_owned() } else { number.to_string() };
        let circle = container(text(mark).font(crate::typography::BUTTON)
            .style(appearance::paint(if active {BG} else {tint})))
            .center(px(if wide {42} else {32}))
            .style(move |theme| {
                let p = appearance::palette(theme);
                container::Style {
                    background: Some((if active { p.gold } else { p.bg }).into()),
                    border: Border {
                        color: p.foreground(tint),
                        width: if active { 2. } else { 1. },
                        radius: 50.into(),
                    },
                    ..Default::default()
                }
            });
        let line = |visible: bool, filled: bool| {
            container(horizontal_space()).width(Fill).height(2)
                .style(move |theme| {
                    let p = appearance::palette(theme);
                    let color = if filled { p.accent } else { p.edge };
                    container::Style {
                        background: visible.then(|| color.into()),
                        ..Default::default()
                    }
                })
        };
        let track = row![line(number > 1, number <= current), circle, line(number < 4, completed)]
            .align_y(Alignment::Center);
        let mut item = column![track].spacing(6).width(Fill);
        if wide {
            item = item.push(container(text(name).size(px(18))
                .style(appearance::paint(tint))).center_x(Fill));
        }
        bar = bar.push(item);
    }
    if wide {
        bar.into()
    } else {
        let index = usize::from(current.saturating_sub(1)).min(3);
        column![bar, widget_heading(steps[index])].spacing(8).into()
    }
}

fn companion_group(name:&'static str)->&'static str {
    match name {
        "Damage / DPS"=>"Damage",
        "Healing"=>"Companion healing",
        "Tank / Survivability"=>"Survival and aggro",
        "Support / Utility"=>"Companion buffs and enemy debuffs",
        "Behavior / AI"=>"Positioning, targeting and skill use",
        "Companion tactics"=>"Companion tactics",
        _=>name
    }
}
fn metric_choice(d:&Value,k:&'static str,u:&'static str,l:&str,inline:bool)->Option<El<'static>> {
    let choices:&[&str]=match k {
        "fluidity"|"reliability"=>&["1","2","3","4","5","6","7","8","9","10"],
        "barSwaps"=>&["Smooth","Occasional delay","Frequent delay","Single bar"],
        "resourcePressure"=>&["Neither","Magicka","Stamina","Both"],
        "damageFocus"|"tauntResponse"|"healResponse"|"commandResponse"=>&["Always","Usually","Sometimes","Never","Not tested"],
        "hazardResponse"=>&["Moved clear","Moved too late","Stayed in danger","Mixed","No hazards"],
        "ultimateUse"=>&["Automatic","On my command","Never used","Not unlocked"],
        "positioning"=>&["Held position","Too close","Too far","Out of sight","Inconsistent"],
        "abilityUsage"=>&["Consistent","Delayed","Missed key skills","Interrupted"],
        "targeting"=>&["Stayed on target","Switched appropriately","Switched unexpectedly","Lost target"],
        "movement"=>&["Followed well","Lagged behind","Got stuck","Moved too often"],
        _=>return None,
    };
    let current=value(&d["measurements"][k]);
    let mut list=vec!["—".to_string()];
    list.extend(choices.iter().map(|s|s.to_string()));
    if !current.is_empty() && !list.contains(&current){list.push(current.clone());}
    let selected=if current.is_empty(){"—".to_owned()}else{current};
    let picker=crate::keys::picker(list,Some(selected),move|x|
        j(Measure(k,u,if x=="—"{String::new()}else{x}))).width(Fill).padding(8);
    Some(if inline {
        row![crate::typography::label(l.to_owned()).width(iced::Length::FillPortion(2)),
             container(picker).width(iced::Length::FillPortion(3))]
            .spacing(14).align_y(Alignment::Center).into()
    } else {
        column![cap(l),picker].spacing(5).width(Fill).into()
    })
}
fn form(d: &Value, g: &'static str, k: &'static str, l: &str) -> El<'static> {
    use crate::companions::{ONE_HAND, QUALITIES, TRAITS, WEAPONS};
    let opts: &[&str] = match k {
        "activity" => &["World boss","Dungeon","Trial","Arena","Delve","Training dummy","Overland","Other"],
        "difficulty" => &["Normal","Veteran","Hard mode","Not applicable"],
        "party" => &["Solo","Group"],
        "assistance" => &["Companion alone","Player with companion","Group"],
        "startingRange" => &["Melee","Ranged","Mixed"],
        "commands" => &["None","Attack","Recall","Attack and recall"],
        "weaponType" => &WEAPONS,
        "weapon2" => &ONE_HAND,
        "weaponTrait" | "weapon2Trait" => &TRAITS,
        "weaponQuality" | "weapon2Quality" => &QUALITIES,
        _ => &[],
    };
    if matches!(g,"conditions"|"customCompanionConfig") && !opts.is_empty() {
        let raw = s(&d[g], k);
        let current = if k.ends_with("Trait") { crate::companions::trait_label(raw) } else { raw };
        let mut list = vec!["—".to_owned()];
        list.extend(opts.iter().map(|x| x.to_string()));
        if !current.is_empty() && !opts.contains(&current) {
            list.push(current.to_owned());
        }
        let selected = if current.is_empty() { "—" } else { current }.to_owned();
        return column![
            cap(l),
            crate::keys::picker(list, Some(selected), move |x| j(Set(
                g,
                k,
                if x == "—" { String::new() } else { x }
            )))
            .padding(10)
            .width(Fill)
        ]
        .spacing(5)
        .width(Fill)
        .into();
    }
    entry(
        l,
        &val(if g.is_empty() { &d[k] } else { &d[g][k] }),
        move |x| Set(g, k, x),
    )
}
fn joined(v: &Value, k: &str) -> String {
    arr(v, k).iter().map(val).collect::<Vec<_>>().join(", ")
}
fn line(l: &str, x: impl Into<String>) -> El<'static> {
    gear_line(l, x, "")
}
fn gear_color(quality: &str) -> Color {
    crate::player::QUALITY
        .into_iter()
        .find(|q| q.eq_ignore_ascii_case(quality.trim()))
        .map(super::companion_view::tone)
        .unwrap_or(INK)
}
fn gear_line(l: &str, x: impl Into<String>, quality: &str) -> El<'static> {
    row![
        crate::typography::label(l.to_owned())
            .size(crate::typography::px(15))
            .width(180)
            .style(crate::appearance::paint(MUTED)),
        crate::typography::label(x.into())
            .style(crate::appearance::paint(gear_color(quality)))
            .width(Fill)
    ]
    .spacing(10)
    .into()
}
#[derive(Clone, PartialEq, Eq)]
struct Choice(String, String);
impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
fn choose(
    data: &Value,
    d: &Value,
    k: &'static str,
    label: &str,
    rows: &[Value],
    none: &str,
) -> El<'static> {
    let mut list = vec![Choice(String::new(), none.into())];
    let id = val(&d[k]);
    for v in rows {
        let mut n = val(&v["name"]);
        if let Some(c) = find(arr(data, "characters"), &v["characterId"]) {
            n = format!("{}   ·   {}", val(&c["name"]), n)
        }
        if list.iter().any(|o| o.1 == n) {
            n += &format!("  ({})", list.len())
        }
        list.push(Choice(val(&v["id"]), n))
    }
    let current = list
        .iter()
        .find(|o| o.0 == id)
        .cloned()
        .unwrap_or(Choice(id, "Historical selection".into()));
    column![
        cap(label),
        crate::keys::picker(list, Some(current), move |x| j(Set("", k, x.0)))
            .width(Fill)
            .padding(10)
    ]
    .spacing(6)
    .width(Fill)
    .into()
}
fn columns(items: Vec<El<'static>>, wide: bool) -> El<'static> {
    let mut it = items.into_iter();
    let mut out = Column::new().spacing(12);
    while let Some(x) = it.next() {
        let mut r = row![x].spacing(14);
        if wide {
            if let Some(y) = it.next() {
                r = r.push(y)
            }
        }
        out = out.push(r)
    }
    out.into()
}
fn who(data: &Value, d: &Value, c: bool) -> String {
    let mut names = vec![];
    if c {
        names.push(
            find(arr(data, "companions"), &d["companionId"])
                .map(|x| val(&x["name"]))
                .unwrap_or_else(|| val(&d["companionName"])),
        );
        names.push(val(&d["companionBuildSnapshot"]["name"]))
    }
    let p = if d["playerBuildSnapshot"].is_object() {
        &d["playerBuildSnapshot"]
    } else {
        &d["buildSnapshot"]
    };
    if !s(p, "characterName").is_empty() {
        names.push(val(&p["characterName"]))
    } else if let Some(ch) = find(arr(data, "characters"), &p["characterId"]) {
        names.push(val(&ch["name"]))
    }
    names.push(val(&p["name"]));
    names.retain(|x| !x.is_empty());
    names.join("   ·   ")
}
fn search(v: &Value, q: &str) -> bool {
    match v {
        Value::Object(map) => map
            .iter()
            .any(|(k, x)| k != "id" && !k.ends_with("Id") && k != "photo" && search(x, q)),
        Value::Array(items) => items.iter().any(|x| search(x, q)),
        Value::String(x) => x.to_lowercase().contains(q),
        Value::Number(n) => n.to_string().contains(q),
        _ => false,
    }
}
fn readable(k: &str) -> String {
    let mut out = String::new();
    if let Some(rest) = k.strip_prefix("weapon2") {
        return format!("Weapon 2 {}", readable(rest)).trim().into();
    }
    for c in k.chars() {
        if c.is_uppercase() {
            out.push(' ')
        }
        if out.is_empty() {
            out.extend(c.to_uppercase())
        } else {
            out.push(c)
        }
    }
    out
}
fn snapshot(v: &Value, depth: u8) -> El<'static> {
    let mut body = Column::new().spacing(8);
    if let Some(map) = v.as_object() {
        for (k, x) in map {
            if k == "id" || k.ends_with("Id") || k == "photo" || x.is_null() || x == "" {
                continue;
            }
            if x.is_array() || x.is_object() {
                if depth < 5 {
                    body = body.push(cap(readable(k))).push(snapshot(x, depth + 1))
                }
            } else {
                let quality = match k.as_str() {
                    "weapon2" | "weapon2Trait" | "weapon2Quality" => s(v, "weapon2Quality"),
                    "weaponType" | "weapon" | "weaponQuality" | "weaponTrait" => {
                        s(v, "weaponQuality")
                    }
                    "quality" => s(v, "quality"),
                    _ => "",
                };
                body = body.push(gear_line(&readable(k), val(x), quality))
            }
        }
    } else if let Some(a) = v.as_array() {
        for (i, x) in a.iter().enumerate() {
            if x.is_object() {
                let mut parts = vec![];
                for k in [
                    "slot",
                    "type",
                    "name",
                    "weight",
                    "set",
                    "quality",
                    "trait",
                    "enchantment",
                ] {
                    if !val(&x[k]).is_empty() {
                        parts.push(val(&x[k]))
                    }
                }
                if !parts.is_empty() {
                    body = body.push(gear_line(
                        &format!("{}", i + 1),
                        parts.join("   ·   "),
                        s(x, "quality"),
                    ));
                    let off = &x["offHand"];
                    if !s(off, "type").is_empty() {
                        body = body.push(gear_line(
                            &format!("Bar {} off hand", i + 1),
                            ["type", "set", "quality", "trait", "enchantment"]
                                .iter()
                                .map(|k| s(off, k))
                                .filter(|v| !v.is_empty())
                                .collect::<Vec<_>>()
                                .join("   ·   "),
                            s(off, "quality"),
                        ));
                    }
                } else if depth < 5 {
                    body = body.push(snapshot(x, depth + 1))
                }
            } else if x.is_array() && depth < 5 {
                body = body.push(snapshot(x, depth + 1))
            } else if x != "" {
                body = body.push(line(&format!("{}", i + 1), val(x)))
            }
        }
    }
    body.into()
}
impl App {
    pub(super) fn encounter_timer(&self) -> El<'static> {
        use crate::session::Control;
        let st=&self.journal;
        let time=crate::session::time(st.timer.seconds());
        let mut bar=row![cap("Encounter timer"),sub(time).style(appearance::paint(SAGE))]
            .align_y(Alignment::Center).spacing(12);
        if st.timer.running() {
            bar=bar.push(btn("Pause",Timer(Control::Pause))).push(btn("Stop",Timer(Control::Stop)));
        } else if !st.timer.stopped {
            let paused=st.timer.paused();
            bar=bar.push(btn(if paused {"Resume"} else {"Start timer"},Timer(Control::Start)));
            if paused { bar=bar.push(btn("Stop",Timer(Control::Stop))); }
        } else if st.pending_time.is_some() {
            let existing=value(&st.draft["measurements"]["damageDuration"]);
            bar=bar.push(cap(format!("Existing time  {existing}")))
                .push(btn("Use recorded time",Timer(Control::Use)))
                .push(link("Keep existing",Timer(Control::Keep)));
        } else {
            bar=bar.push(cap(format!("Encounter time   {}",value(&st.draft["measurements"]["damageDuration"]))))
                .push(link("New timing",Timer(Control::Reset)));
        }
        container(bar.wrap()).width(Fill).padding([8,14])
            .style(|theme|surface(theme,PANEL,EDGE)).into()
    }

    pub(super) fn journal_view(&self) -> El<'_> {
        let st = &self.journal;
        let d = &st.draft;
        let data = &self.reference.data;
        let wide = self.window_width >= 1100.;
        let mut body = Column::new().spacing(15);
        if !st.error.is_empty() {
            body = body.push(crate::typography::label(&st.error).style(crate::appearance::paint(GOLD)))
        }
        if let Some(a) = &st.ask {
            let (prompt,desc,confirm)=match a{
 Delete=>("Delete this test?",format!("“{}” and its {} attachment reference(s) will be removed from the native journal. Stored files stay on disk for recovery. Builds are unaffected.",title(d),arr(d,"attachments").len()),"Delete test"),
 Detach(_)=>("Remove this attachment?","The file stays on disk. Save the test to commit the removal.".into(),"Remove"),
 _=>("Discard this draft?","You’ll lose unsaved changes to this test. Any copied files will remain on disk.".into(),"Discard")};
            return body
                .push(card(
                    column![
                        sub(prompt),
                        crate::typography::label(desc),
                        row![
                            btn("Keep working", Cancel),
                            crate::keys::button(crate::typography::button_text(confirm))
                                .on_press(j(Confirm))
                                .style(button::danger)
                                .padding(8)
                        ]
                        .spacing(12)
                    ]
                    .spacing(16),
                ))
                .into();
        }
        if let Some((i, p)) = &st.preview {
            let a = &d["attachments"][*i];
            let mut v = column![
                btn("Back to test", ClosePreview),
                sub(val(&a["name"])),
                crate::typography::label(val(&a["caption"]))
            ]
            .spacing(12);
            v = match p {
                Preview::Text(t) => v.push(crate::typography::label(t)),
                Preview::Image(h) => v.push(image(h.clone()).width(Fill)),
            };
            return body.push(card(v)).into();
        }
        if !st.editing() && st.index.is_none() {
            if self.page == 15 {
                if let Some(filters) = &st.analytics {
                    return analytics::view(data,filters,self.window_width >= 990.);
                }
                body = body.push(card(row![
                    column![sub("Companion analytics"),cap("Compare builds, personal bests and encounter trends")].spacing(4).width(Fill),
                    btn("Compare performance",Analytics(Some(Default::default())))
                ].spacing(12).align_y(Alignment::Center)));
            }
            let mut list = vec![];
            let q = st.query.trim().to_lowercase();
            let c=self.page==15;
            {
                for (i, t) in arr(data, key(c)).iter().enumerate() {
                    let name = who(data, t, c);
                    if !q.is_empty() && !name.to_lowercase().contains(&q) && !search(t, &q) {
                        continue;
                    }
                    list.push((c, i, t, name))
                }
            }
            list.sort_by(|a, b| {
                s(b.2, "date")
                    .cmp(s(a.2, "date"))
                    .then_with(|| s(b.2, "updatedAt").cmp(s(a.2, "updatedAt")))
            });
            body = body
                .push(
                    row![
                        sub(format!(
                            "{} record{}",
                            list.len(),
                            if list.len() == 1 { "" } else { "s" }
                        )),
                        horizontal_space(),
                        btn(if c {"New companion test"}else{"New player test"}, New(c))
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .push(
                    row![
                        text_input("Search tests, builds, measurements or notes…", &st.query)
                            .on_input(|x| j(Search(x)))
                        .padding(10)
                    ]
                    .spacing(12),
                );
            if list.is_empty() {
                body = body.push(card(
                    column![
                        sub("No matching tests"),
                        crate::typography::label("Start a new test or change your search.")
                    ]
                    .spacing(10),
                ))
            }
            for (c, i, t, name) in list {
                let mut info = column![
                    row![
                        cap(if c { "COMPANION" } else { "PLAYER" }),
                        crate::typography::label(val(&t["date"])).style(crate::appearance::paint(MUTED)),
                        horizontal_space(),
                        crate::typography::label(format!(
                            "{} file{}",
                            arr(t, "attachments").len(),
                            if arr(t, "attachments").len() == 1 {
                                ""
                            } else {
                                "s"
                            }
                        ))
                        .style(crate::appearance::paint(MUTED))
                    ]
                    .spacing(14),
                    crate::typography::label(title(t)).size(crate::typography::px(21))
                ]
                .spacing(7)
                .width(Fill);
                let meta = [name, val(&t["target"]), joined(t, "testTypes")]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("   ·   ");
                if !meta.is_empty() {
                    info = info.push(crate::typography::label(meta).size(crate::typography::px(15)).style(crate::appearance::paint(SAGE)))
                }
                body = body.push(find::context(card(
                    row![info, btn("View test", Open(c, i))]
                        .spacing(14)
                        .align_y(Alignment::Center),
                ),self.page,&val(&t["id"]),c))
            }
            return body.into();
        }
        let kind = if st.comp { "Companion" } else { "Player" };
        if st.editing() {
            let steps = if st.comp {["Setup","Results","Encounter notes","Review"]}else{[
                "Identification",
                "Measurements",
                "Conditions & files",
                "Review",
            ]};
            body = body.push(
                row![
                    sub(format!("{kind} test   /   {} of 4", st.step)),
                    horizontal_space(),
                    link("Cancel", Leave(None, None))
                ]
                .align_y(Alignment::Center),
            );
            body = body.push(test_progress(steps, st.step, wide && crate::typography::px(16) <= 18.0));
            if st.comp && st.step > 1 {
                if let Some(c)=find(arr(data,"companions"),&d["companionId"]) {
                    let snapshot=s(&d["companionBuildSnapshot"],"name");
                    let build=if snapshot.is_empty() {
                        find(arr(c,"builds"),&d["buildId"]).map(|b|s(b,"name")).unwrap_or("Custom build")
                    } else {snapshot};
                    let target=val(&d["target"]);
                    let identity=row![
                        companion_view::face(c,self.companions.photos.get(s(c,"id")),64.),
                        column![sub(val(&c["name"])),crate::typography::label(build.to_owned())].spacing(3).width(Fill),
                        container(crate::typography::label(target).size(crate::typography::px(18))
                            .style(appearance::paint(GOLD))).width(Fill).align_x(Alignment::End)
                    ].align_y(Alignment::Center).spacing(16);
                    body=body.push(card(identity));
                }
            }
        } else {
            body = body.push(
                row![
                    btn(if st.analytics.is_some() {"‹ Analytics"} else {"‹ All tests"}, Back),
                    horizontal_space(),
                    btn("Edit test", Edit),
                    crate::keys::button(crate::typography::button_text("Delete test"))
                        .on_press(j(Delete))
                        .style(button::danger)
                        .padding(8)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
        }
        if !st.editing() {
            let mut options=vec![Choice(String::new(),"Compare with another test…".into())];
            for (i,v) in arr(data,key(st.comp)).iter().enumerate(){
                if Some(i)!=st.index && v.is_object(){
                    options.push(Choice(i.to_string(),format!("{}  ·  {}  ·  #{}",title(v),val(&v["date"]),i+1)));
                }
            }
            let selected=options.iter().find(|x|x.0.parse::<usize>().ok()==st.compare).cloned();
            body=body.push(card(column![sub("Repeat test"),
                cap("Reuse the conditions and clear results. Choose which gear and skills to capture."),
                row![btn("Saved snapshot",Repeat(false)),btn("Current builds",Repeat(true))].spacing(8),
                crate::keys::picker(options,selected,|x|j(Compare(x.0.parse().ok()))).width(Fill).padding(9)
            ].spacing(9)));
            if let Some(i)=st.compare {
                if let Some(other)=arr(data,key(st.comp)).get(i) {
                    let mut historical=State::default();
                    historical.load(other.clone(),st.comp,Some(i),0);
                    body=body.push(comparison(d,&historical.draft,wide,st.comp));
                }
            }
        }
        if st.editing() && !st.comp {
            body=body.push(self.encounter_timer());
        }
        match st.step {
            1 => {
                let mut id = column![
                    sub("Test details"),
                    form(d, "", "title", "Title  ·  optional"),
                    columns(
                        vec![
                            form(d, "", "date", "Date  ·  YYYY-MM-DD"),
                            form(d, "", "target", "Target or encounter")
                        ],
                        wide
                    )
                ]
                .spacing(12);
                if st.comp {
                    let c = find(arr(data, "companions"), &d["companionId"]);
                    id = id.push(columns(
                        vec![
                            choose(
                                data,
                                d,
                                "companionId",
                                "Companion",
                                arr(data, "companions"),
                                "Choose a companion",
                            ),
                            choose(
                                data,
                                d,
                                "buildId",
                                "Companion build",
                                c.map(|v| arr(v, "builds")).unwrap_or_default(),
                                "Custom configuration",
                            ),
                        ],
                        wide,
                    ))
                }
                if !st.comp {
                    id=id.push(choose(data,d,"playerBuildId","Player build",arr(data,"playerBuilds"),"No linked player build"));
                }
                id=id.push(crate::typography::label("Selecting a build captures its current gear and skills. Existing snapshots stay unchanged unless you change the selection.").size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)));
                body = body.push(card(id));
                let mut types = column![
                    sub(if st.comp {"What did the companion do?"}else{"What did you test on your build?"}),
                    crate::typography::label("Select any combination, or leave blank for custom results and notes.")
                        .size(crate::typography::px(15))
                ]
                .spacing(10);
                for &(t, _) in groups(st.comp) {
                    if t=="Encounter" {continue}
                    types = types.push(
                        crate::keys::checkbox(if st.comp {companion_group(t)}else{t}, arr(d, "testTypes").iter().any(|x| x == t))
                            .on_toggle(move |x| j(Toggle(t, x))),
                    )
                }
                body = body.push(card(types))
            }
            2 => {
                body=body.push(crate::typography::label("Optional results · blank means unmeasured. Use seconds, M:SS or H:MM:SS for times."));
                for &(t, fields) in groups(st.comp).iter().rev() {
                    if st.comp && matches!(t,"Companion tactics"|"Behavior / AI") {continue;}
                    if t!="Encounter" && !arr(d, "testTypes").iter().any(|x| x == t)
                        && !fields
                            .iter()
                            .any(|(k, _, _)| !value(&d["measurements"][*k]).is_empty())
                    {
                        continue;
                    }
                    let mut inputs = vec![];
                    for &(k, l, u) in fields {
                        if st.comp && k=="buffsApplied" && value(&st.original["measurements"][k]).is_empty() {
                            continue;
                        }
                        let label = if u.is_empty() {
                            l.into()
                        } else {
                            format!("{l}  ·  {u}")
                        };
                        if let Some(choice)=metric_choice(d,k,u,&label,false){inputs.push(choice);continue}
                        inputs.push(entry(&label, &value(&d["measurements"][k]), move |x| {
                            Measure(k, u, x)
                        }))
                    }
                    body = body.push(card(column![sub(if st.comp {companion_group(t)}else{t}), columns(inputs, wide)].spacing(12)))
                }
                if st.comp && arr(d,"customMeasurements").is_empty() && !st.expanded.contains(&"customMetrics"){
                    body=body.push(link("Add custom measurements",Expand("customMetrics")));
                }else{
                let mut custom = column![row![
                    sub("Custom measurements"),
                    horizontal_space(),
                    btn("Add measurement", Add)
                ]
                .align_y(Alignment::Center)]
                .spacing(12);
                for (i, x) in arr(d, "customMeasurements").iter().enumerate() {
                    let field = move |k, l| entry(l, &val(&x[k]), move |v| Custom(i, k, v));
                    custom = custom.push(
                        row![
                            field("name", "Name"),
                            field("value", "Value"),
                            field("unit", "Unit"),
                            link("Remove", Remove(i))
                        ]
                        .align_y(Alignment::End)
                        .spacing(8),
                    )
                }
                body = body.push(card(custom))
                }
            }
            3 => {
                if st.comp {
                    let mut behavior=column![sub("Companion behavior")].spacing(7);
                    let mut visible=false;
                    for &(group,fields) in groups(true) {
                        if !matches!(group,"Companion tactics"|"Behavior / AI") {continue;}
                        if !arr(d,"testTypes").iter().any(|t|t==group)
                            && !fields.iter().any(|(k,_,_)|!value(&d["measurements"][*k]).is_empty()) {continue;}
                        for &(k,l,u) in fields {
                            let answer=metric_choice(d,k,u,l,wide).unwrap_or_else(||
                                entry(l,&value(&d["measurements"][k]),move |x|Measure(k,u,x)));
                            behavior=behavior.push(answer);
                            visible=true;
                        }
                    }
                    if visible {body=body.push(card(behavior));}
                    body=body.push(card(column![
                        sub("Encounter notes"),
                        text_editor(&st.body).on_action(|x|j(Notes(x))).height(230).padding(14),
                        entry("Tags  ·  separate with commas",&arr(d,"tags").iter().map(val).collect::<Vec<_>>().join(","),|x|Set("","tags",x))
                    ].spacing(10)));
                    let more=st.expanded.contains(&"encounterExtras");
                    body=body.push(card(column![sub("Encounter"),
                        columns(vec![form(d,"conditions","activity","Activity"),form(d,"conditions","difficulty","Difficulty"),
                            form(d,"conditions","assistance","What assistance did the companion have?"),form(d,"conditions","location","Zone or instance")],wide),
                        link(if more {"Hide extra conditions and gear"}else{"More conditions and custom gear"},Expand("encounterExtras"))
                    ].spacing(12)));
                    if more {
                        body=body.push(card(choose(data,d,"playerBuildId","Linked build for context (optional)",arr(data,"playerBuilds"),"No linked build")));
                    }
                }
                for (k, l, fields) in [
                    ("conditions", "Test conditions", if st.comp {COMPANION_EXTRAS}else{CONDITIONS}),
                    (
                        "customCompanionConfig",
                        "Custom companion configuration",
                        CONFIG,
                    ),
                ] {
                    if st.comp && !st.expanded.contains(&"encounterExtras"){continue}
                    if k != "conditions" && !st.comp {
                        continue;
                    }
                    body = body.push(card(
                        column![
                            sub(l),
                            columns(
                                fields
                                    .iter()
                                    .filter(|&&(a, _)| (!a.starts_with("weapon2")
                                        || crate::companions::ONE_HAND
                                            .contains(&s(&d[k], "weaponType")))
                                        && (a != "weaponDetails" || !s(&d[k], a).is_empty()))
                                    .map(|&(a, b)| form(d, k, a, b))
                                    .collect(),
                                wide
                            )
                        ]
                        .spacing(14),
                    ))
                }
                if !st.comp {body = body.push(card(
                    column![
                        sub("Notes and observations"),
                        text_editor(&st.body)
                            .on_action(|x| j(Notes(x)))
                            .height(165)
                            .padding(12),
                        entry(
                            "Tags  ·  separate with commas",
                            &arr(d, "tags").iter().map(val).collect::<Vec<_>>().join(","),
                            |x| Set("", "tags", x)
                        )
                    ]
                    .spacing(10),
                ))}
            }
            _ => {
                let mut intro = column![
                    cap(format!("{kind}   /   {}", val(&d["date"]))),
                    crate::typography::label(title(d)).size(crate::typography::px(25)),
                    sub(who(data, d, st.comp))
                ]
                .spacing(9);
                for (l, x) in [
                    ("Target", val(&d["target"])),
                    ("Test types", joined(d, "testTypes")),
                    ("Tags", joined(d, "tags")),
                ] {
                    if !x.is_empty() {
                        intro = intro.push(line(l, x))
                    }
                }
                body = body.push(card(intro));
                for (k, l) in [
                    ("playerBuildSnapshot", "Player build snapshot"),
                    ("companionBuildSnapshot", "Companion build snapshot"),
                ] {
                    if !st.comp && k=="companionBuildSnapshot" {continue}
                    if d[k].is_object() {
                        let show = st.expanded.contains(&k);
                        let mut v = column![row![
                            sub(l),
                            horizontal_space(),
                            link(
                                if show { "Hide" } else { "Show gear and skills" },
                                Expand(k)
                            )
                        ]
                        .align_y(Alignment::Center)]
                        .spacing(12);
                        if show {
                            v = v.push(snapshot(&d[k], 0))
                        }
                        body = body.push(card(v))
                    }
                }
                let mut metrics = column![sub("Measurements")].spacing(10);
                let mut any = false;
                if let Some(map) = d["measurements"].as_object() {
                    for (k, e) in map {
                        let x = value(e);
                        if x.is_empty() {
                            continue;
                        }
                        let (_, l, u) = groups(st.comp)
                            .iter()
                            .flat_map(|g| g.1)
                            .find(|f| f.0 == k)
                            .copied()
                            .unwrap_or(("", k.as_str(), ""));
                        any = true;
                        metrics = metrics
                            .push(line(l, format!("{x} {}", e["unit"].as_str().unwrap_or(u))))
                    }
                }
                for e in arr(d, "customMeasurements") {
                    any = true;
                    metrics = metrics.push(line(
                        &val(&e["name"]),
                        format!("{} {}", val(&e["value"]), val(&e["unit"])),
                    ))
                }
                if any {
                    body = body.push(card(metrics))
                }
                for (k, l) in [
                    ("conditions", "Test conditions"),
                    ("customCompanionConfig", "Custom companion configuration"),
                ] {
                    if !st.comp && k=="customCompanionConfig" {continue}
                    if d[k]
                        .as_object()
                        .is_some_and(|m| m.values().any(|x| !val(x).is_empty()))
                    {
                        body = body.push(card(column![sub(l), snapshot(&d[k], 0)].spacing(12)))
                    }
                }
                if !val(&d["notes"]).is_empty() {
                    body = body.push(card(
                        column![sub("Notes and observations"), crate::typography::label(val(&d["notes"]))].spacing(10),
                    ))
                }
            }
        }
        if matches!(st.step, 0 | 3 | 4) {
            let mut files = column![sub(format!(
                "Attachments   ·   {}",
                arr(d, "attachments").len()
            ))]
            .spacing(14);
            if st.step == 3 {
                files = files.push(
                    row![
                        btn("Add files", Pick),
                        crate::typography::label("PNG, JPEG, WebP, TXT, CSV or LOG   ·   25 MiB each")
                            .size(crate::typography::px(14))
                            .style(crate::appearance::paint(MUTED))
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
            }
            for (i, a) in arr(d, "attachments").iter().enumerate() {
                let mut r = row![
                    crate::typography::label(val(&a["name"])).width(Fill),
                    btn("Preview", Inspect(i))
                ]
                .align_y(Alignment::Center)
                .spacing(10);
                if st.step == 3 {
                    r = r.push(link("Remove", Detach(i)))
                }
                let mut item = column![r].spacing(8);
                if st.step == 3 {
                    item = item.push(entry("Caption", &val(&a["caption"]), move |v| {
                        Caption(i, v)
                    }))
                } else if !val(&a["caption"]).is_empty() {
                    item =
                        item.push(crate::typography::label(val(&a["caption"])).style(crate::appearance::paint(MUTED)))
                }
                files = files.push(
                    container(item)
                        .padding(12)
                        .style(|theme| surface(theme, BG, EDGE)),
                )
            }
            body = body.push(card(files))
        }
        if st.editing() {
            let mut nav = iced::widget::Row::new();
            if st.step > 1 {
                nav = nav.push(card_action("Previous", j(Step(st.step - 1))))
            }
            body = body.push(nav.push(horizontal_space()).push(if st.step == 4 {
                btn("Save test", Save)
            } else {
                btn("Continue", Step(st.step + 1))
            }))
        }
        body.into()
    }
}

#[test]
fn journal_uses_build_quality_palette() {
    for q in crate::player::QUALITY {
        assert_eq!(gear_color(q), super::companion_view::tone(q));
        assert_eq!(gear_color(&q.to_lowercase()), gear_color(q));
    }
    for q in ["", "Tank", "Unknown"] {
        assert_eq!(gear_color(q), INK)
    }
}

fn comparison(a:&Value,b:&Value,wide:bool,comp:bool)->El<'static>{
    let mut body=column![row![sub("Test comparison"),horizontal_space(),link("Close comparison",Compare(None))],
        cap("A = open test   ·   B = selected test   ·   Difference = B minus A")].spacing(10);
    if ["target","conditions","testTypes","customCompanionConfig"].iter().any(|k|a[*k]!=b[*k])
        || val(&a["target"]).is_empty() || a["conditions"].as_object().is_none_or(|c|c.is_empty()) {
        body=body.push(crate::typography::label("Conditions differ or are incomplete. Review both setups before interpreting differences.")
            .style(crate::appearance::paint(GOLD)));
    }
    let metrics=analysis::compare(a,b,comp);
    if metrics.is_empty(){body=body.push(cap("No measured results."));}
    for m in metrics {
        let result=m.numbers();
        let mut r=iced::widget::Row::new().spacing(8);
        for i in 0..2 {
            let x=if m.values[i].is_empty(){"—".into()}else{format!("{} {}",m.values[i],m.units[i])};
            let mut cell=column![cap(format!("{}   {x}",if i==0{"A"}else{"B"}))].width(Fill).spacing(5);
            if let Some((x,y))=result {
                let max=x.max(y);
                let ratio=if max==0.{0.}else if i==0{x/max}else{y/max};
                cell=cell.push(iced::widget::progress_bar(0.0..=1.,ratio as f32).height(7));
            }
            r=r.push(cell);
        }
        let diff=if let Some((x,y))=result{
            let unit=if m.units[0]=="%" {"percentage points"} else {m.units[0].as_str()};
            format!("   ·   {:+.2} {unit}",y-x)
        } else if m.units[0]!=m.units[1] && m.values.iter().all(|s|!s.is_empty()) {
            "   ·   Different units".to_owned()
        }else{String::new()};
        body=body.push(sub(format!("{}{diff}",m.label))).push(r);
    }
    let mut details=vec![];
    for (prefix,d) in [("A",a),("B",b)] {
        let mut col=column![sub(format!("{prefix}  ·  {}",title(d))),cap(val(&d["date"])),
            line("Target",val(&d["target"]))].spacing(7).width(Fill);
        if comp {col=col.push(line("Companion",val(&d["companionName"])));}
        for (k,l) in [("conditions","Conditions"),("playerBuildSnapshot","Player snapshot"),
            ("companionBuildSnapshot","Companion snapshot"),("customCompanionConfig","Custom setup")]{
            if !comp && matches!(k,"companionBuildSnapshot"|"customCompanionConfig"){continue}
            if d[k].as_object().is_some_and(|v|!v.is_empty()){col=col.push(sub(l)).push(snapshot(&d[k],0));}
        }
        details.push(col.into());
    }
    card(body.push(columns(details,wide)))
}
