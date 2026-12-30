use super::companion_view::tone;
use super::*;
use crate::{
    companions::{rows, val, ROLES, SLOTS},
    player::{Action::*, *},
};
use iced::widget::{column, horizontal_rule, text_editor, Row};
use Msg::Player as P;

fn primary(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t).size(crate::typography::px(15)))
        .padding([8, 12])
        .on_press(P(a))
        .into()
}
fn link(t: &'static str, a: Action) -> El<'static> {
    if matches!(t, "Edit" | "Delete" | "Duplicate" | "Set active") {
        return card_action(t, P(a));
    }
    crate::keys::button(crate::typography::button_text(t).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(P(a))
        .into()
}
fn display(s: &str) -> &str {
    if s.is_empty() {
        "—"
    } else {
        s
    }
}
fn field<'a>(b: &'a Value, path: String, title: &'static str, opts: &[&str], edit: bool) -> El<'a> {
    let value = b.pointer(&path).and_then(Value::as_str).unwrap_or("");
    let color = if title == "Quality" || title == "Role" {
        tone(value)
    } else {
        INK
    };
    let control: El = if !edit {
        crate::typography::label(display(value))
            .style(crate::appearance::paint(color))
            .size(crate::typography::px(16))
            .into()
    } else if opts.is_empty() {
        text_input(title, value)
            .on_input(move |s| P(Change(path.clone(), s)))
            .size(crate::typography::px(15))
            .padding(8)
            .into()
    } else {
        let mut list = vec!["—".to_string()];
        list.extend(opts.iter().map(|s| s.to_string()));
        let selected = display(value).to_string();
        if !list.contains(&selected) {
            list.push(selected.clone())
        }
        crate::keys::picker(list, Some(selected), move |t| {
            P(Change(
                path.clone(),
                if t == "—" { String::new() } else { t },
            ))
        })
        .width(Fill)
        .padding(8)
        .text_size(14)
        .into()
    };
    column![
        crate::typography::label(title)
            .size(crate::typography::px(13))
            .style(crate::appearance::paint(if title == "Ultimate" {
                GOLD
            } else {
                MUTED
            })),
        control
    ]
    .width(Fill)
    .spacing(5)
    .into()
}
#[derive(Clone, PartialEq)]
struct Character(String, String);
impl std::fmt::Display for Character {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
fn character(v: &Value, b: &Value, edit: bool) -> El<'static> {
    let mut opts = vec![Character(String::new(), "Unassigned".into())];
    for c in rows(v, "characters") {
        opts.push(Character(
            val(c, "id").into(),
            format!("{} ({})", val(c, "name"), val(c, "server")),
        ))
    }
    let selected = opts
        .iter()
        .find(|x| x.0 == val(b, "characterId"))
        .cloned()
        .unwrap_or_else(|| Character(val(b, "characterId").into(), "Missing character".into()));
    let control: El = if edit {
        crate::keys::picker(opts, Some(selected), |x| {
            P(Change("/characterId".into(), x.0))
        })
        .text_size(14)
        .width(Fill)
        .padding(8)
        .into()
    } else {
        crate::typography::label(selected.1).into()
    };
    column![
        crate::typography::label("Character")
            .style(crate::appearance::paint(MUTED))
            .size(crate::typography::px(13)),
        control
    ]
    .spacing(5)
    .width(Fill)
    .into()
}
fn controls(v: &Value, b: &Value, detail: bool) -> El<'static> {
    let id = val(b, "id").to_owned();
    let mut line = Row::new().spacing(5).align_y(Alignment::Center);
    if !detail {
        line = line.push(card_action("View", P(View(id.clone()))))
    }
    line = line
        .push(if detail {
            primary("Edit", Edit(id.clone()))
        } else {
            link("Edit", Edit(id.clone()))
        })
        .push(link("Duplicate", Duplicate(id.clone())));
    if owner(v, b).is_some_and(|c| active_id(v, c) != id) {
        line = line.push(link("Set active", Activate(id.clone())))
    }
    line.push(super::version_view::history_button("",&id))
        .push(horizontal_space())
        .push(link("Delete", Ask(id))).wrap()
        .into()
}
fn progress(b: &Value) -> String {
    let n = |k: &str| {
        rows(b, k)
            .iter()
            .filter(|slot| {
                [
                    "type",
                    "weapon",
                    "weight",
                    "trait",
                    "quality",
                    "enchantment",
                    "set",
                ]
                .iter()
                .any(|key| !val(slot, key).is_empty())
            })
            .count()
    };
    let w = if rows(b, "weapons").is_empty() && !val(b, "weapon").is_empty() {
        1
    } else {
        n("weapons")
    };
    format!(
        "Gear  {}/10     •     Weapons  {w}/2     •     Skills  {}/12",
        n("armor"),
        rows(b, "skills")
            .iter()
            .filter(|s| s.as_str().is_some_and(|x| !x.trim().is_empty()))
            .count()
    )
}
fn summary<'a>(v: &Value, b: &'a Value) -> El<'a> {
    let active = owner(v, b).is_some_and(|c| active_id(v, c) == val(b, "id"));
    let mut top = row![crate::typography::label(val(b, "name"))
        .size(crate::typography::px(21))
        .style(crate::appearance::paint(if active { SAGE } else { INK }))
        .width(Fill)]
    .spacing(10)
    .align_y(Alignment::Center);
    if active {
        top = top.push(label("ACTIVE"))
    }
    let class = if val(b, "className").is_empty() {
        owner(v, b).map(|c| val(c, "className")).unwrap_or("")
    } else {
        val(b, "className")
    };
    let mut body = column![
        top,
        row![
            crate::typography::label(display(class).to_owned()).style(crate::appearance::paint(MUTED)),
            crate::typography::label(display(val(b, "role"))).style(crate::appearance::paint(tone(val(b, "role")))),
            horizontal_space(),
            crate::typography::label(display(val(b, "status")))
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(GOLD))
        ]
        .spacing(10),
        crate::typography::label(progress(b)).size(crate::typography::px(15)),
        crate::typography::label(format!("Sets    {}", display(&sets(b))))
            .style(crate::appearance::paint(MUTED))
            .size(crate::typography::px(14))
    ]
    .spacing(10);
    if !val(b, "priorities").is_empty() {
        body = body.push(crate::typography::label(val(b, "priorities")).size(crate::typography::px(14)))
    }
    container(body.push(horizontal_rule(1)).push(controls(v, b, false)))
        .padding(16)
        .width(Fill)
        .style(move |theme| surface(theme, PANEL, if active { SAGE } else { EDGE }))
        .into()
}
fn grid<'a>(items: Vec<El<'a>>, count: usize) -> El<'a> {
    let mut body = Column::new().spacing(12);
    let mut line = Row::new().spacing(12);
    let len = items.len();
    for (i, item) in items.into_iter().enumerate() {
        line = line.push(item);
        if (i + 1) % count == 0 || i + 1 == len {
            for _ in 0..(count - (i + 1) % count) % count {
                line = line.push(horizontal_space())
            }
            body = body.push(line);
            line = Row::new().spacing(12)
        }
    }
    body.into()
}
fn equipment(b: &Value, i: usize, edit: bool) -> El<'_> {
    let weapons = i >= 10;
    let key = if weapons { "weapons" } else { "armor" };
    let j = if weapons { i - 10 } else { i };
    let slot = &b[key][j];
    let q = val(slot, "quality");
    let name = if weapons {
        format!("Bar {} • Main hand", j + 1)
    } else {
        SLOTS[i].into()
    };
    let f = |k: &str, t, opts: &[&str]| field(b, format!("/{key}/{j}/{k}"), t, opts, edit);
    let mut body = column![row![
        crate::typography::label(name)
            .style(crate::appearance::paint(if q.is_empty() {
                INK
            } else {
                tone(q)
            }))
            .size(crate::typography::px(18)),
        horizontal_space(),
        crate::typography::label(q).style(crate::appearance::paint(tone(q))).size(crate::typography::px(14))
    ]
    .align_y(Alignment::Center)]
    .spacing(10);
    let quality = f("quality", "Quality", &QUALITY);
    if weapons || i < 7 {
        let kind = if weapons {
            f("type", "Weapon type", &TYPES)
        } else {
            f("weight", "Weight", &["Light", "Medium", "Heavy"])
        };
        body = body.push(row![kind, quality].spacing(10))
    } else {
        body = body.push(quality)
    }
    body = body.push(f("set", "Set", &[])).push(
        row![
            f("trait", "Trait", &[]),
            f("enchantment", "Enchantment", &[])
        ]
        .spacing(10),
    );
    let first = val(slot, "type");
    let second = val(&slot["offHand"], "type");
    let types = &crate::companions::ONE_HAND;
    if weapons && types.contains(&first) && (edit || types.contains(&second)) {
        let g = |k: &str, t, opts: &[&str]| {
            field(b, format!("/weapons/{j}/offHand/{k}"), t, opts, edit)
        };
        body = body
            .push(horizontal_rule(1))
            .push(label("Off hand (optional)"))
            .push(
                row![
                    g("type", "Weapon 2", types),
                    g("quality", "Quality", &QUALITY)
                ]
                .spacing(10),
            )
            .push(g("set", "Set", &[]))
            .push(
                row![
                    g("trait", "Trait", &[]),
                    g("enchantment", "Enchantment", &[])
                ]
                .spacing(10),
            );
        if types.contains(&second) && ![first, second].contains(&"Shield") {
            let bonus = |w: &str| match w {
                "Sword" => "Weapon and Spell Damage",
                "Dagger" => "Critical Chance",
                "Axe" => "Critical Damage",
                _ => "Offensive Penetration",
            };
            body = body.push(
                crate::typography::label(format!(
                    "Twin Blade and Blunt (if learned)\n{first} · {}\n{second} · {}",
                    bonus(first),
                    bonus(second)
                ))
                .size(crate::typography::px(14)),
            );
        }
    }
    card(body)
}
fn skills(b: &Value, bar: usize, edit: bool) -> El<'_> {
    let mut list = column![label(if bar == 0 {
        "BAR 1   /   PRIMARY"
    } else {
        "BAR 2   /   OPTIONAL"
    })]
    .spacing(10);
    for (i, t) in [
        "Skill 1", "Skill 2", "Skill 3", "Skill 4", "Skill 5", "Ultimate",
    ]
    .into_iter()
    .enumerate()
    {
        list = list.push(field(b, format!("/skills/{}", 6 * bar + i), t, &[], edit))
    }
    if bar == 1 {
        list = list.push(
            crate::typography::label("Leave empty for a one-bar build.")
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED)),
        )
    }
    card(list)
}
impl App {
    fn library(&self) -> El<'_> {
        let st = &self.player;
        let v = &self.reference.data;
        let mut roles = vec!["All roles".to_owned()];
        roles.extend(ROLES.map(String::from));
        let mut body = column![row![
            text_input("Search builds, characters or sets…", &st.search)
                .on_input(|q| P(Find(q)))
                .padding(9),
            crate::keys::picker(
                roles,
                Some(if st.role.is_empty() {
                    "All roles".into()
                } else {
                    st.role.clone()
                }),
                |s| P(Role(s))
            )
            .padding(9)
            .width(163)
            .text_size(14),
            primary("New build", New)
        ]
        .spacing(12)
        .align_y(Alignment::Center)]
        .spacing(18);
        let q = st.search.to_lowercase();
        let mut found = false;
        for c in rows(v, "characters").iter().map(Some).chain([None]) {
            let name = c
                .map(|x| format!("{}   ·   {}", val(x, "name"), val(x, "server")))
                .unwrap_or("Unassigned".into());
            let builds = rows(v, "playerBuilds")
                .iter()
                .filter(|b| match c {
                    Some(c) => b["characterId"] == c["id"],
                    None => owner(v, b).is_none(),
                })
                .filter(|b| {
                    st.role.is_empty() || st.role == "All roles" || val(b, "role") == st.role
                })
                .filter(|b| {
                    q.is_empty()
                        || format!(
                            "{} {} {} {} {}",
                            name,
                            val(b, "name"),
                            val(b, "className"),
                            val(b, "role"),
                            sets(b)
                        )
                        .to_lowercase()
                        .contains(&q)
                })
                .map(|b| find::context(summary(v, b),7,val(b,"id"),false))
                .collect::<Vec<_>>();
            if builds.is_empty() {
                continue;
            }
            found = true;
            let count = if self.window_width >= 1800. {
                3
            } else if self.window_width >= 1300. {
                2
            } else {
                1
            };
            body = body
                .push(
                    crate::typography::label(format!("{}    /    {}", name, builds.len()))
                        .size(crate::typography::px(19))
                        .style(crate::appearance::paint(GOLD)),
                )
                .push(grid(builds, count))
        }
        if !found {
            body = body.push(card(
                crate::typography::label(if rows(v, "playerBuilds").is_empty() {
                    "No player builds yet. Choose New build to get started."
                } else {
                    "No matching builds. Try another name or role."
                })
                .style(crate::appearance::paint(MUTED)),
            ))
        }
        body.into()
    }
    pub(super) fn player_view(&self) -> El<'_> {
        let st = &self.player;
        let b = &st.draft;
        let v = &self.reference.data;
        if st.leave.is_some() {
            return card(
                column![
                    crate::typography::label("Discard unsaved build changes?").size(crate::typography::px(22)),
                    crate::typography::label("Leaving this editor will lose your unsaved gear, skills and notes."),
                    row![
                        primary("Keep editing", Keep),
                        crate::keys::button(crate::typography::button_text("Discard changes"))
                            .style(button::danger)
                            .padding(9)
                            .on_press(P(Discard))
                    ]
                    .spacing(12)
                ]
                .spacing(14),
            );
        }
        if st.page == Page::Library {
            return self.library();
        }
        let (tests, files, kept) = impact(v, &st.selected);
        if st.page == Page::Confirm {
            return card(column![crate::typography::label(format!("Delete “{}”?",val(b,"name"))).size(crate::typography::px(24)).style(crate::appearance::paint(GOLD)),
crate::typography::label("This removes the build from your native workspace, including its gear, skills, notes and build details."),
horizontal_rule(1),
crate::typography::label(format!("Player tests to delete     {tests}\nAttachment references to remove     {files}")).style(crate::appearance::paint(iced::color!(0xf0a29a))),
crate::typography::label(format!("Companion tests to keep     {kept}")).style(crate::appearance::paint(SAGE)),
crate::typography::label("These companion tests keep their results. Their link to this build and its saved player build snapshot will be cleared."),
crate::typography::label("Original files stay untouched. You can undo this in Settings only until the next workspace save.").size(crate::typography::px(15)).style(crate::appearance::paint(MUTED)),
row![primary("Cancel",Cancel),horizontal_space(),crate::keys::button(crate::typography::button_text("Delete build and linked tests")).style(button::danger).padding(10).on_press(P(Delete(st.selected.clone())))].align_y(Alignment::Center)].spacing(16));
        }
        let edit = st.page == Page::Editor;
        let mut body = Column::new().spacing(14);
        if edit {
            body = body.push(
                row![
                    crate::typography::label(if st.new { "New build" } else { "Edit build" })
                        .size(crate::typography::px(22))
                        .style(crate::appearance::paint(SAGE)),
                    horizontal_space(),
                    primary("Cancel", Cancel),
                    primary("Save build", Save)
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
        } else {
            body = body
                .push(
                    row![
                        primary("Back to library", List),
                        crate::typography::label(val(b, "name"))
                            .size(crate::typography::px(22))
                            .style(crate::appearance::paint(SAGE))
                            .width(Fill)
                    ]
                    .spacing(14)
                    .align_y(Alignment::Center),
                )
                .push(controls(v, b, true))
        }
        let mut tabs = Row::new().spacing(4);
        for (i, t) in TABS.iter().enumerate() {
            tabs = tabs.push(if i == st.tab {
                primary(t, Tab(i))
            } else {
                link(t, Tab(i))
            })
        }
        body = body.push(tabs);
        let simple = |k: &str, t, opts: &[&str]| field(b, format!("/{k}"), t, opts, edit);
        let wide = self.window_width >= 1150.;
        let columns = if self.window_width >= 1600. {
            3
        } else if wide {
            2
        } else {
            1
        };
        match st.tab {
            0 => {
                let mut overview = column![
                    row![simple("name", "Build name *", &[]), character(v, b, edit)].spacing(12),
                    row![
                        simple("className", "Class", &[]),
                        simple("role", "Role", &ROLES),
                        simple("status", "Status", &STATES)
                    ]
                    .spacing(12),
                    horizontal_rule(1),
                    crate::typography::label(progress(b)).style(crate::appearance::paint(SAGE)),
                    crate::typography::label(format!("Equipment sets    {}", display(&sets(b))))
                ]
                .spacing(16);
                if !val(b, "sets").is_empty() {
                    overview = overview.push(simple("sets", "Legacy set notes", &[]))
                }
                body = body.push(card(overview));
                if !st.new {
                    let mut history=column![label("TESTING JOURNAL"),crate::typography::label(format!("{tests} player tests    •    {kept} companion tests    •    {files} player attachment references"))].spacing(10);
                    for (key, player) in [("playerTests", true), ("companionTests", false)] {
                        for t in rows(v, key)
                            .iter()
                            .filter(|t| linked(t, player, &st.selected))
                        {
                            history = history.push(
                                crate::typography::label(format!(
                                    "{}   ·   {}   ·   {}",
                                    if player { "Player" } else { "Companion" },
                                    display(val(t, "date")),
                                    display(val(t, "title"))
                                ))
                                .size(crate::typography::px(14))
                                .style(crate::appearance::paint(MUTED)),
                            )
                        }
                    }
                    body = body.push(card(history))
                }
            }
            1 => {
                body = body.push(grid(
                    (0..7).map(|i| equipment(b, i, edit)).collect(),
                    columns,
                ))
            }
            2 => {
                body = body
                    .push(grid(
                        (7..10).map(|i| equipment(b, i, edit)).collect(),
                        columns,
                    ))
                    .push(grid(
                        (10..12).map(|i| equipment(b, i, edit)).collect(),
                        columns.min(2),
                    ))
            }
            3 => body = body.push(grid(vec![skills(b, 0, edit), skills(b, 1, edit)], 2)),
            _ => {
                let mut blocks = vec![];
                for (i, (k, title)) in NOTES.into_iter().enumerate() {
                    let content: El = if edit {
                        text_editor(&st.notes[i])
                            .height(135)
                            .size(crate::typography::px(15))
                            .on_action(move |a| P(Note(i, a)))
                            .into()
                    } else {
                        crate::typography::label(display(val(b, k))).into()
                    };
                    blocks.push(card(column![label(title), content].spacing(10)))
                }
                body = body.push(grid(blocks, if wide { 2 } else { 1 }))
            }
        }
        if edit && st.tab != 0 {
            body = body.push(row![
                primary("Cancel", Cancel),
                horizontal_space(),
                primary("Save build", Save)
            ])
        }
        body.into()
    }
}
