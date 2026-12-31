use super::*;
use crate::{
    companions::rows,
    crafting::{Action::*, *},
    economy::timezone,
};
use chrono::Utc;
use iced::widget::column;
use Msg::Craft as C;
fn btn(x: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(x).size(crate::typography::px(15)))
        .padding([8, 12])
        .on_press(C(a))
        .into()
}
fn link(x: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(x).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(C(a))
        .into()
}
fn head(x: impl Into<String>) -> iced::widget::Text<'static> {
    crate::typography::label(x.into()).font(crate::typography::HEADING)
        .size(crate::typography::px(20)).style(crate::appearance::paint(INK))
}
fn small(x: impl Into<String>) -> iced::widget::Text<'static> {
    crate::typography::label(x.into())
        .size(crate::typography::px(14))
        .style(crate::appearance::paint(MUTED))
}
fn options<const N: usize>(items: [&str; N]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|x| (x.to_string(), x.to_string()))
        .collect()
}
#[derive(Clone, PartialEq, Eq)]
struct Choice(String, String);
impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
fn menu(
    k: &'static str,
    l: &'static str,
    empty: &str,
    mut items: Vec<(String, String)>,
    value: &str,
    edit: bool,
) -> El<'static> {
    if !empty.is_empty() {
        items.insert(0, (String::new(), empty.to_owned()))
    }
    let opts = items
        .into_iter()
        .map(|(a, b)| Choice(a, b))
        .collect::<Vec<_>>();
    let current = opts
        .iter()
        .find(|c| c.0 == value)
        .cloned()
        .unwrap_or_else(|| Choice(value.to_string(), value.to_string()));
    column![
        label(l),
        crate::keys::picker(opts, Some(current), move |v| C(if edit {
            Set(k, v.0)
        } else {
            Filter(k, v.0)
        }))
        .width(Fill)
        .padding(9)
        .text_size(15)
    ]
    .width(Fill)
    .spacing(5)
    .into()
}
fn characters(d: &Value) -> Vec<(String, String)> {
    rows(d, "characters")
        .iter()
        .map(|v| {
            (
                s(v, "id").into(),
                format!("{}  {}", s(v, "name"), s(v, "server")),
            )
        })
        .collect()
}
fn field(v: &Value, k: &'static str, l: &'static str) -> El<'static> {
    column![
        label(l),
        text_input("", s(v, k))
            .on_input(move |x| C(Set(k, x)))
            .padding(10)
    ]
    .spacing(5)
    .width(Fill)
    .into()
}
fn search(st: &State, prompt: &str) -> El<'static> {
    row![
        text_input(prompt, st.filter("q"))
            .on_input(|x| C(Filter("q", x)))
            .padding(10),
        link("Reset", Clear)
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}
fn line(v: &Value) -> String {
    [s(v, "trait"), s(v, "item")]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("  ·  ")
}
fn show_time(t: &Timer) -> String {
    match t.stage {
        0 => format!("{} left", countdown(t.remaining)),
        1 => format!("Starts in {}", countdown(t.remaining)),
        _ => "Completed".into(),
    }
}
fn no_results() -> El<'static> {
    card(
        crate::typography::label("No matches. Try a different search or reset the filters.")
            .style(crate::appearance::paint(MUTED)),
    )
}
impl App {
    pub(super) fn research_widget(&self) -> Option<El<'_>> {
        let d = &self.reference.data;
        let now = Utc::now();
        let keep = d["settings"]["nativeAutoRemoveResearch"] == false;
        let active = entries(d, now, &self.tasks.who)
            .into_iter()
            .filter_map(|(_, v, t)| {
                t.filter(|x| x.stage == 0 || keep && x.stage == 2)
                    .map(|t| (v, t))
            })
            .collect::<Vec<_>>();
        if active.is_empty() && !self.dashboard_customizing {
            return None;
        }
        let mut out = column![widget_title(self.scheme(), 9, if keep {
            "Trait research"
        } else {
            "Active research"
        })]
        .spacing(9);
        if active.is_empty() {
            out = out.push(small("Appears while research is active."))
        }
        for (v, t) in active.iter().take(4) {
            out = out
                .push(crate::typography::label(line(v)))
                .push(small(format!("{}   ·   {}", owner(v, d), s(v, "craft"))))
                .push(crate::typography::label(show_time(t)).font(crate::typography::BUTTON).style(crate::appearance::paint(SAGE)))
                .push(meter(t.progress, SAGE))
        }
        if active.len() > 4 {
            out = out.push(small(format!("{} more in Crafting", active.len() - 4)))
        }
        Some(card(out.push(link("View research", GoResearch))))
    }
    pub(super) fn craft_view(&self) -> El<'_> {
        let st = &self.crafting;
        let d = &self.reference.data;
        let tz = timezone(d);
        let mut body = Column::new().spacing(15);
        if !st.error.is_empty() {
            body = body.push(crate::typography::label(&st.error).style(crate::appearance::paint(GOLD)))
        }
        if st.leave.is_some() {
            return body
                .push(card(
                    column![
                        head("Discard research changes?"),
                        crate::typography::label("Your unsaved edits will be lost."),
                        row![
                            btn("Keep editing", Keep),
                            crate::keys::button(crate::typography::button_text("Discard"))
                                .style(button::danger)
                                .on_press(C(Discard))
                        ]
                        .spacing(12)
                    ]
                    .spacing(14),
                ))
                .into();
        }
        if let Some(i) = st.delete {
            let v = &d["research"][i];
            return body
                .push(card(
                    column![
                        head("Remove research?"),
                        crate::typography::label(format!(
                            "{}   ·   {}   ·   {}",
                            owner(v, d),
                            s(v, "craft"),
                            line(v)
                        )),
                        small("This removes the tracker entry from the native workspace."),
                        row![
                            btn("Cancel", Cancel),
                            crate::keys::button(crate::typography::button_text("Remove"))
                                .style(button::danger)
                                .on_press(C(Confirm))
                        ]
                        .spacing(12)
                    ]
                    .spacing(14),
                ))
                .into();
        }
        if st.editing() {
            let v = &st.draft;
            let mut f = column![
                head("Trait research"),
                row![
                    menu(
                        "characterId",
                        "Character",
                        "Account-wide",
                        characters(d),
                        s(v, "characterId"),
                        true
                    ),
                    menu("craft", "Craft", "", options(TRADES), s(v, "craft"), true)
                ]
                .spacing(12),
                row![
                    field(v, "trait", "Trait  ·  required"),
                    field(v, "item", "Item piece")
                ]
                .spacing(12),
                row![
                    field(v, "started", "Started  ·  YYYY-MM-DD HH:MM"),
                    field(v, "durationHours", "Duration in hours")
                ]
                .spacing(12),
                small(format!(
                    "{}   ·   Enter 0.5 for 30 minutes.",
                    crate::setup::zone(&d["settings"])
                ))
            ]
            .spacing(16);
            if let Some(t) = timer(v, tz, Utc::now()) {
                f = f.push(
                    crate::typography::label(format!(
                        "Estimated finish   {}   ·   {}",
                        local_time(t.end, tz),
                        show_time(&t)
                    ))
                    .style(crate::appearance::paint(SAGE)),
                )
            }
            return body
                .push(card(f.push(row![
                    btn("Cancel", Cancel),
                    horizontal_space(),
                    btn("Save research", Save)
                ])))
                .into();
        }
        let mut bar = iced::widget::Row::new().spacing(10);
        for (i, x) in ["Trait research", "Alchemy", "Enchanting"]
            .into_iter()
            .enumerate()
        {
            bar = bar.push(if i == st.tab {
                btn(x, Tab(i))
            } else {
                link(x, Tab(i))
            })
        }
        body = body.push(bar.align_y(Alignment::Center));
        if st.tab == 1 {
            return body.push(alchemy(st)).into();
        }
        if st.tab == 2 {
            return body.push(enchant(st)).into();
        }
        let now = Utc::now();
        let all = entries(d, now, st.filter("who"));
        let count = all
            .iter()
            .filter(|(_, _, t)| t.as_ref().is_some_and(|x| x.stage == 0))
            .count();
        body = body
            .push(
                row![
                    head(format!("Active research · {count}")),
                    small(crate::setup::zone(&d["settings"]).to_string()),
                    horizontal_space(),
                    btn("Add research", Edit(None))
                ]
                .spacing(14)
                .align_y(Alignment::Center).wrap(),
            )
            .push(
                crate::keys::checkbox(
                    "Auto-remove completed traits from the main list and Dashboard",
                    d["settings"]["nativeAutoRemoveResearch"] != false,
                )
                .on_toggle(|v| C(AutoRemove(v))),
            )
            .push(crate::typography::label("Completed research stays available under Completed.").size(crate::typography::px(14)))
            .push(search(st, "Search trait, item or character…"))
            .push(
                row![
                    menu(
                        "who",
                        "Character",
                        "All characters",
                        characters(d),
                        st.filter("who"),
                        false
                    ),
                    menu(
                        "trade",
                        "Craft",
                        "All crafts",
                        options(TRADES),
                        st.filter("trade"),
                        false
                    ),
                    menu(
                        "stage",
                        "Status",
                        "All statuses",
                        options(STAGES),
                        st.filter("stage"),
                        false
                    )
                ]
                .spacing(10),
            );
        let mut found = false;
        for (i, v, t) in all {
            let stage = STAGES[t.as_ref().map_or(3, |x| x.stage)];
            if st.filter("stage").is_empty()
                && stage == "Completed"
                && d["settings"]["nativeAutoRemoveResearch"] != false
                || !st.filter("stage").is_empty() && stage != st.filter("stage")
                || !st.filter("trade").is_empty() && s(v, "craft") != st.filter("trade")
                || !format!("{} {} {}", owner(v, d), line(v), s(v, "craft"))
                    .to_lowercase()
                    .contains(&st.filter("q").to_lowercase())
            {
                continue;
            }
            found = true;
            let mut r = column![
                row![
                    head(line(v)).width(Fill),
                    link("Edit", Edit(Some(i))),
                    link("Remove", Delete(i))
                ]
                .align_y(Alignment::Center),
                small(format!(
                    "{}   ·   {}   ·   {}",
                    owner(v, d),
                    s(v, "craft"),
                    stage
                ))
            ]
            .spacing(9);
            if let Some(t) = t {
                r = r
                    .push(
                        row![
                            small(format!(
                                "{}   –   {}",
                                local_time(t.start, tz),
                                local_time(t.end, tz)
                            )),
                            horizontal_space(),
                            crate::typography::label(show_time(&t)).style(crate::appearance::paint(GOLD))
                        ]
                        .align_y(Alignment::Center),
                    )
                    .push(meter(t.progress, if t.stage == 0 { GOLD } else { SAGE }))
            } else {
                r = r.push(
                    crate::typography::label("Edit the start time or duration to resume tracking.")
                        .style(crate::appearance::paint(GOLD)),
                )
            }
            body = body.push(find::context(card(r),9,s(v,"id"),false))
        }
        if !found {
            body=body.push(if rows(d,"research").is_empty(){card(column![head("Track your first trait"),small("Use the start time and duration shown in game."),btn("Add research", Edit(None))].spacing(8))}else{no_results()})
        }
        body.into()
    }
}
fn mode(st: &State, choices: &[&'static str]) -> El<'static> {
    let mut bar = iced::widget::Row::new().spacing(10);
    for (i, &name) in choices.iter().enumerate() {
        let k = i.to_string();
        let active = st.filter("mode") == k || st.filter("mode").is_empty() && i == 0;
        let a = Filter("mode", k);
        bar = bar.push(if active { btn(name, a) } else { link(name, a) })
    }
    bar.align_y(Alignment::Center).into()
}
fn alchemy(st: &State) -> El<'static> {
    let mut b = column![mode(
        st,
        &["Recipes", "Mix reagents", "Reagents", "Solvents"]
    )]
    .spacing(14);
    let reagents = rows(&DATA, "alchemyReagents");
    let q = st.filter("q").trim().to_lowercase();
    let mix_mode = st.filter("mode") == "1";
    if st.filter("mode") == "3" {
        let mut left = column![head("Potion solvents")].spacing(10);
        let mut right = column![head("Poison solvents")].spacing(10);
        for x in rows(&DATA, "potion") {
            left = left.push(crate::typography::label(format!(
                "{}   ·   {}",
                x[0].as_str().unwrap(),
                x[1].as_str().unwrap()
            )))
        }
        for x in rows(&DATA, "poison") {
            right = right.push(crate::typography::label(format!(
                "{}   ·   {}",
                x[0].as_str().unwrap(),
                x[1].as_str().unwrap()
            )))
        }
        return b.push(row![card(left), card(right)].spacing(14)).into();
    }
    if st.filter("mode") == "2" {
        b = b.push(search(st, "Search reagent or trait…"));
        let mut any = false;
        for r in reagents {
            if !r.to_string().to_lowercase().contains(&q) {
                continue;
            }
            any = true;
            b = b.push(card(
                column![
                    head(r[0].as_str().unwrap()),
                    crate::typography::label(names(&r[1]).join("   ·   "))
                ]
                .spacing(7),
            ))
        }
        if !any {
            b = b.push(no_results())
        }
        return b.into();
    }
    let mut chosen = vec![];
    if mix_mode {
        let mut slots = iced::widget::Row::new().spacing(10);
        for (k, l) in [
            ("a", "First reagent"),
            ("b", "Second reagent"),
            ("c", "Third reagent"),
        ] {
            let n = st.filter(k);
            if !n.is_empty() {
                chosen.push(n)
            }
            let opts = reagents
                .iter()
                .map(|r| {
                    let n = r[0].as_str().unwrap().to_owned();
                    (n.clone(), n)
                })
                .collect();
            slots = slots.push(menu(k, l, "Choose…", opts, n, false))
        }
        b = b.push(slots).push(
            row![
                small("Match any recipe containing all chosen reagents."),
                horizontal_space(),
                link("Clear mix", Clear)
            ]
            .align_y(Alignment::Center),
        );
        if chosen.is_empty() {
            return b
                .push(card(crate::typography::label("Choose one to three reagents to find recipes.")))
                .into();
        }
        if chosen
            .iter()
            .enumerate()
            .any(|(i, x)| chosen[..i].contains(x))
        {
            return b
                .push(
                    crate::typography::label("Choose a different reagent in each slot.")
                        .style(crate::appearance::paint(GOLD)),
                )
                .into();
        }
        if chosen.len() > 1 {
            let shared = mix(&chosen);
            b = b.push(card(
                column![
                    label("TRAITS SHARED BY ALL SELECTED REAGENTS"),
                    crate::typography::label(if shared.is_empty() {
                        "None".to_owned()
                    } else {
                        shared.join("   ·   ")
                    })
                    .style(crate::appearance::paint(SAGE))
                ]
                .spacing(7),
            ))
        }
    } else {
        b = b.push(
            row![
                search(st, "Search name, effect or ingredient…"),
                crate::keys::picker(
                    ["All products", "Potion", "Poison"],
                    Some(match st.filter("product") {
                        "Potion" => "Potion",
                        "Poison" => "Poison",
                        _ => "All products",
                    }),
                    |v| C(Filter("product", v.into()))
                )
                .padding(10)
            ]
            .spacing(10),
        )
    }
    let mut any = false;
    for (i, p) in PRODUCTS.iter().enumerate() {
        if !mix_mode
            && (!q.is_empty() && !p.to_string().to_lowercase().contains(&q)
                || matches!(st.filter("product"), "Potion" | "Poison")
                    && p["type"] != st.filter("product"))
        {
            continue;
        }
        let matches = recipes(p, &chosen);
        if matches.is_empty() {
            continue;
        }
        any = true;
        let mut effects = Vec::new();
        for r in &matches {
            for effect in names(&r["effects"]) {
                if !effects.contains(&effect) {
                    effects.push(effect)
                }
            }
        }
        if effects.is_empty() {
            effects = names(&p["effects"])
        }
        let show = st.open == Some(i);
        let mut item = column![
            row![
                head(s(p, "name")).width(Fill),
                link(
                    if show { "Hide recipes" } else { "Show recipes" },
                    Expand(i)
                )
            ]
            .align_y(Alignment::Center),
            small(format!(
                "{}   ·   {}   ·   {} recipe{}",
                s(p, "type"),
                s(p, "solvent"),
                matches.len(),
                if matches.len() == 1 { "" } else { "s" }
            )),
            crate::typography::label(effects.join("   ·   ")).size(crate::typography::px(15))
        ]
        .spacing(8);
        if show {
            item = item.push(small(s(p, "summary")));
            for r in matches {
                item = item.push(
                    container(
                        column![
                            crate::typography::label(names(&r["reagents"]).join("  +  "))
                                .style(crate::appearance::paint(GOLD)),
                            crate::typography::label(names(&r["effects"]).join("   ·   ")).size(crate::typography::px(15)),
                            small(s(r, "description"))
                        ]
                        .spacing(6),
                    )
                    .width(Fill)
                    .style(|theme| surface(theme, BG, EDGE))
                    .padding(12),
                )
            }
        }
        b = b.push(card(item))
    }
    if !any {
        b = b.push(no_results())
    }
    b.into()
}
fn enchant(st: &State) -> El<'static> {
    let runes = &*DATA;
    let mut b = column![mode(st, &["Glyphs", "Rune finder", "Rune directory"])].spacing(14);
    let finder = st.filter("mode") == "1";
    let aspects = rows(runes, "aspect");
    let aspect = aspects
        .iter()
        .find(|x| x[0] == st.filter("aspect"))
        .unwrap_or(&aspects[4]);
    let quality = |x: &Value| {
        match x[1].as_str().unwrap() {
            "Base" => "Normal",
            "Artifact" => "Epic",
            _ => x[1].as_str().unwrap(),
        }
        .to_owned()
    };
    if st.filter("mode") == "2" {
        let mut p = column![
            head("Potency"),
            small("Additive    /    Subtractive    /    Level")
        ]
        .spacing(10);
        for x in rows(runes, "potency") {
            p = p.push(crate::typography::label(names(x).join("   /   ")).size(crate::typography::px(15)))
        }
        let mut e = column![head("Essence")].spacing(9);
        for x in rows(runes, "essence") {
            e = e.push(crate::typography::label(names(x).join("   ·   ")).size(crate::typography::px(15)))
        }
        let mut a = column![head("Aspect")].spacing(9);
        for x in aspects {
            a = a.push(
                crate::typography::label(names(x).join("   ·   ")).style(crate::appearance::paint(
                    super::companion_view::tone(&quality(x)),
                )),
            )
        }
        return b
            .push(card(a))
            .push(row![card(p), card(e)].spacing(12))
            .into();
    }
    let aspect_name = aspect[0].as_str().unwrap();
    let ap = menu(
        "aspect",
        "Aspect",
        "",
        aspects
            .iter()
            .map(|x| {
                (
                    x[0].as_str().unwrap().into(),
                    format!("{} · {}", x[0].as_str().unwrap(), quality(x)),
                )
            })
            .collect(),
        aspect_name,
        false,
    );
    if finder {
        let essence = rows(runes, "essence")
            .iter()
            .map(|x| (x[0].as_str().unwrap().into(), names(x).join(" · ")))
            .collect();
        b = b
            .push(
                row![
                    menu(
                        "essence",
                        "Essence",
                        "All essences",
                        essence,
                        st.filter("essence"),
                        false
                    ),
                    menu(
                        "potency",
                        "CP 160 potency",
                        "Both",
                        vec![
                            ("Repora".into(), "Repora · Additive".into()),
                            ("Itade".into(), "Itade · Subtractive".into())
                        ],
                        st.filter("potency"),
                        false
                    ),
                    ap
                ]
                .spacing(10),
            )
            .push(link("Reset runes", Clear))
    } else {
        b = b.push(search(st, "Search glyph, effect or rune…")).push(
            row![
                menu(
                    "slot",
                    "Equipment",
                    "All slots",
                    options(["Weapon", "Armor", "Jewelry"]),
                    st.filter("slot"),
                    false
                ),
                menu(
                    "polarity",
                    "Polarity",
                    "Both",
                    options(["Additive", "Subtractive"]),
                    st.filter("polarity"),
                    false
                ),
                ap
            ]
            .spacing(10),
        )
    }
    b = b.push(small(
        "CP 160 catalog   ·   Effect values are reference examples and do not scale with aspect.",
    ));
    let mut any = false;
    for g in GLYPHS.iter() {
        if finder {
            if !matches_glyph(g, st.filter("essence"), st.filter("potency")) {
                continue;
            }
        } else if !st.filter("q").is_empty()
            && !g
                .to_string()
                .to_lowercase()
                .contains(&st.filter("q").to_lowercase())
            || ["slot", "polarity"]
                .iter()
                .any(|k| !st.filter(k).is_empty() && g[*k] != st.filter(k))
        {
            continue;
        }
        any = true;
        b = b.push(card(
            column![
                crate::typography::label(s(g, "name")).size(crate::typography::px(20)).style(crate::appearance::paint(
                    super::companion_view::tone(&quality(aspect))
                )),
                small(format!(
                    "{}   ·   {}   ·   {}",
                    s(g, "slot"),
                    s(g, "polarity"),
                    quality(aspect)
                )),
                crate::typography::label(format!(
                    "{}  +  {aspect_name}",
                    names(&g["runes"]).join("  +  ")
                ))
                .style(crate::appearance::paint(GOLD)),
                crate::typography::label(s(g, "effect")).size(crate::typography::px(15))
            ]
            .spacing(8),
        ))
    }
    if !any {
        b = b.push(no_results())
    }
    b.into()
}

impl App {
    pub(super) fn pocket_research(&self)->Option<El<'static>>{
        let data=&self.reference.data;
        let mut entries=entries(data,Utc::now(),&self.tasks.who).into_iter()
            .filter_map(|(_,v,t)|t.filter(|x|x.stage==0 || x.stage==2).map(|t|(v,t))).collect::<Vec<_>>();
        entries.sort_by_key(|(_,t)|(t.stage!=2,t.remaining));
        let ready=entries.iter().filter(|(_,t)|t.stage==2).count();
        let done=self.pocket.completed[8];
        let mut col=column![super::pocket_view::filters(8,done,entries.len()-ready,ready)].spacing(6);
        if (done && ready==0) || (!done && entries.len()==ready){
            col=col.push(crate::typography::label(if done{"No completed research."}else{"No active research."}).size(14));
        }
        for (v,t) in entries.iter().filter(|(_,t)|(t.stage==2)==done){
            col=col.push(crate::typography::label(format!("{}   ·   {}",line(v),show_time(t))).size(14));
        }
        Some(col.into())
    }
}
