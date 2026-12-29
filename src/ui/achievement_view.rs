use super::*;
use crate::{
    achievements::{Action::*, *},
    companions::rows,
};
use iced::widget::{column, text_editor};
use Msg::Achievement as A;
fn btn<'b>(x: &'static str, a: Action) -> El<'b> {
    crate::keys::button(crate::typography::button_text(x).size(crate::typography::px(15)))
        .padding([8, 12])
        .on_press(A(a))
        .into()
}
fn link<'b>(x: &'static str, a: Action) -> El<'b> {
    crate::keys::button(crate::typography::button_text(x).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(A(a))
        .into()
}
fn head<'b>(x: impl Into<String>) -> iced::widget::Text<'b> {
    crate::typography::label(x.into()).font(crate::typography::HEADING)
        .size(crate::typography::px(20)).style(crate::appearance::paint(INK))
}
fn small<'b>(x: impl Into<String>) -> iced::widget::Text<'b> {
    crate::typography::label(x.into())
        .size(crate::typography::px(14))
        .style(crate::appearance::paint(MUTED))
}
fn field<'b>(v: &Value, k: &'static str, l: &'static str) -> El<'b> {
    column![
        label(l),
        text_input("", s(v, k))
            .on_input(move |x| A(Set(k, x)))
            .padding(9)
    ]
    .width(Fill)
    .spacing(5)
    .into()
}
fn menu<'b>(
    key: &'static str,
    l: &'static str,
    values: &[&str],
    current: &str,
    empty: &'static str,
) -> El<'b> {
    let mut options = Vec::<String>::new();
    if !empty.is_empty() {
        options.push(empty.to_owned())
    }
    for &name in values.iter().chain([&current]) {
        if !name.is_empty() && !options.iter().any(|x| x == name) {
            options.push(name.into())
        }
    }
    let value = if current.is_empty() { empty } else { current };
    column![
        label(l),
        crate::keys::picker(options, Some(value.to_owned()), move |x| A(
            if empty.is_empty() {
                Set(key, x)
            } else {
                Filter(key, if x == empty { String::new() } else { x })
            }
        ))
        .padding(9)
        .text_size(15)
        .width(Fill)
    ]
    .spacing(5)
    .width(Fill)
    .into()
}
fn indicator<'b>(l: &'static str, n: String, color: Color) -> El<'b> {
    container(
        column![
            label(l),
            crate::typography::label(n).size(crate::typography::px(24)).style(crate::appearance::paint(color))
        ]
        .spacing(5),
    )
    .padding(13)
    .width(Fill)
    .style(|theme| surface(theme, PANEL, EDGE))
    .into()
}
fn progress<'b>(v: &Value) -> El<'b> {
    let pct = percent(v);
    let m = rows(v, "checklist");
    let mut desc = format!("{} / {}", current(v), target(v));
    if !m.is_empty() {
        desc += &format!(
            "     ·     {} / {} milestones     ·     {}",
            checked(v),
            m.len(),
            if linked(v) { "Linked" } else { "Independent" }
        )
    }
    column![
        row![
            crate::typography::label(desc)
                .size(crate::typography::px(15))
                .style(crate::appearance::paint(INK))
                .width(Fill),
            crate::typography::label(if done(v) { "✓ Complete".to_owned() } else { format!("{pct:.0}%") }).style(crate::appearance::paint(if done(v) {
                SAGE
            } else {
                GOLD
            }))
        ],
        meter(pct, if nearly_done(v) { GOLD } else { SAGE })
    ]
    .spacing(6)
    .into()
}
fn edit_form<'a>(st: &'a State, d: &'a Value) -> El<'a> {
    let t = &st.draft;
    let mut form = column![
        row![
            head(if st.index.is_some() {
                "Edit tracker"
            } else {
                "New tracker"
            }),
            horizontal_space(),
            card_action("Cancel", A(Cancel)),
            iced::widget::horizontal_space().width(14),
            btn("Save tracker", Save)
        ]
        .align_y(Alignment::Center),
        field(t, "title", "Title"),
        row![
            menu("type", "Tracker type", &TYPES, s(t, "type"), ""),
            menu(
                "category",
                "Category",
                &tasks::CATEGORIES,
                s(t, "category"),
                ""
            ),
            menu("priority", "Priority", &PRIORITIES, s(t, "priority"), "")
        ]
        .spacing(10),
        crate::keys::checkbox("Track for one character", t["scope"] == "character").on_toggle(|yes| A(Set(
            "scope",
            if yes { "character" } else { "account" }.into()
        )))
    ]
    .spacing(14);
    if t["scope"] == "character" {
        let names = rows(d, "characters")
            .iter()
            .map(|c| s(c, "name").to_string())
            .collect::<Vec<_>>();
        let mut r = row![field(t, "character", "Character name")]
            .spacing(12)
            .align_y(Alignment::End);
        if !names.is_empty() {
            r = r.push(
                crate::keys::picker(names, None::<String>, |x| A(Set("character", x)))
                    .placeholder("Choose from roster")
                    .padding(9)
                    .width(Fill),
            )
        }
        form = form.push(r)
    }
    form = form
        .push(
            row![
                field(t, "current", "Manual progress"),
                field(t, "target", "Target")
            ]
            .spacing(12),
        )
        .push(
            crate::keys::checkbox("Add one to progress for each checked milestone", linked(t)).on_toggle(
                |yes| {
                    A(Set(
                        "progressMode",
                        if yes { "linked" } else { "independent" }.into(),
                    ))
                },
            ),
        )
        .push(small(
            "Reach the target or check every milestone to complete this tracker.",
        ))
        .push(progress(t))
        .push(label("Notes"))
        .push(
            text_editor(&st.notes)
                .on_action(|x| A(Notes(x)))
                .height(90)
                .padding(9),
        );
    let mut ms = column![row![
        head("Milestones"),
        horizontal_space(),
        btn("Add milestone", Add)
    ]
    .align_y(Alignment::Center)]
    .spacing(10);
    let list = rows(t, "checklist");
    for (i, m) in list.iter().enumerate() {
        let mut r = row![
            crate::keys::checkbox("", m["completed"] == true).on_toggle(move |_| A(Check(i))),
            text_input("Milestone title", s(m, "title"))
                .on_input(move |x| A(Title(i, x)))
                .on_submit(A(Add))
                .padding(9)
        ]
        .align_y(Alignment::Center)
        .spacing(6);
        if i > 0 {
            r = r.push(link("Up", Shift(i, i - 1)))
        }
        if i + 1 < list.len() {
            r = r.push(link("Down", Shift(i, i + 1)))
        }
        ms = ms.push(r.push(link("Remove", Remove(i))))
    }
    if !list.is_empty() {
        ms = ms.push(row![
            link("Add another", Add),
            horizontal_space(),
            btn("Save tracker", Save)
        ])
    }
    column![card(form), card(ms)].spacing(14).into()
}
pub(super) fn confetti<'b>(elapsed: f32, intensity:u8) -> El<'b> {
    let mut bytes = vec![0u8; 640 * 360 * 4];
    let colors = [
        [239, 183, 78, 255],
        [158, 204, 132, 255],
        [134, 191, 252, 255],
        [219, 158, 250, 255],
    ];
    for i in 0..(230 * usize::from(intensity) / 100) {
        let t = elapsed - (i % 13) as f32 * 0.038;
        if t < 0. {
            continue;
        }
        let x = ((i * 137) as f32 + 12. * (t * 5. + i as f32).sin()).rem_euclid(634.) as usize;
        let y = (t * t * (255. + (i % 9) as f32 * 21.)) as usize;
        for yy in y..(y + 4).min(360) {
            let offset = (yy * 640 + x) * 4;
            for pixel in bytes[offset..offset + 12].chunks_mut(4) {
                pixel.copy_from_slice(&colors[i % 4])
            }
        }
    }
    image(iced::widget::image::Handle::from_rgba(640, 360, bytes))
        .height(Fill)
        .width(Fill)
        .content_fit(iced::ContentFit::Fill)
        .into()
}
impl App {
    pub(super) fn achievement_view(&self) -> El<'_> {
        let st = &self.achievements;
        let d = &self.reference.data;
        let all = rows(d, "achievements");
        let mut body = Column::new().spacing(14);
        if !st.error.is_empty() {
            body = body.push(crate::typography::label(&st.error).style(crate::appearance::paint(GOLD)))
        }
        if st.leave.is_some() {
            return body
                .push(card(
                    column![
                        head("Discard unsaved tracker changes?"),
                        row![
                            btn("Keep editing", Keep),
                            crate::keys::button(crate::typography::button_text("Discard"))
                                .style(button::danger)
                                .on_press(A(Discard))
                        ]
                        .spacing(12)
                    ]
                    .spacing(16),
                ))
                .into();
        }
        if let Some(i) = st.delete {
            let v = &d["achievements"][i];
            return body
                .push(card(
                    column![
                        head("Delete tracker?"),
                        crate::typography::label(format!(
                            "This removes “{}” and all {} milestones from your native workspace.",
                            s(v, "title"),
                            rows(v, "checklist").len()
                        )),
                        row![
                            btn("Cancel", Cancel),
                            crate::keys::button(crate::typography::button_text("Delete tracker"))
                                .on_press(A(Confirm))
                                .style(button::danger)
                        ]
                        .spacing(12)
                    ]
                    .spacing(15),
                ))
                .into();
        }
        if st.editing() {
            return body.push(edit_form(st, d)).into();
        }
        let total = all.len();
        let complete = all.iter().filter(|t| done(t)).count();
        let near = all.iter().filter(|t| nearly_done(t)).count();
        let avg = all.iter().map(percent).sum::<f32>() / total.max(1) as f32;
        let stats = iced::widget::stack![row![
            indicator("ACTIVE", (total - complete).to_string(), INK),
            indicator("NEARLY DONE", near.to_string(), GOLD),
            indicator("COMPLETED", complete.to_string(), SAGE),
            indicator("OVERALL", format!("{avg:.0}%"), INK)
        ]
        .spacing(10)];

        body = body.push(stats).push(small(
            "Nearly done includes unfinished trackers at least two-thirds complete.",
        ));
        let mut bar = iced::widget::Row::new()
            .spacing(6)
            .align_y(Alignment::Center);
        for name in STATUSES {
            let action = Filter("status", name.into());
            bar = bar.push(if st.filter("status") == name {
                btn(name, action)
            } else {
                crate::keys::button(crate::typography::button_text(name).size(crate::typography::px(15)))
                    .style(button::secondary)
                    .padding([8, 12])
                    .on_press(A(action))
                    .into()
            })
        }
        body = body
            .push(
                bar.push(btn("New tracker", Edit(None))).wrap(),
            )
            .push(
                row![
                    text_input(
                        "Search titles, milestones, characters or notes…",
                        st.filter("q")
                    )
                    .on_input(|x| A(Filter("q", x)))
                    .padding(10),
                    link("Reset filters", Clear)
                ]
                .align_y(Alignment::Center)
                .spacing(10),
            );
        let owners = all.iter().map(|t| owner(t, d)).collect::<Vec<_>>();
        let mut types = TYPES.to_vec();
        let mut categories = tasks::CATEGORIES.to_vec();
        for t in all {
            types.push(s(t, "type"));
            categories.push(s(t, "category"))
        }
        let filters = [
            menu("type", "Type", &types, st.filter("type"), "All types"),
            menu(
                "category",
                "Category",
                &categories,
                st.filter("category"),
                "All categories",
            ),
            menu("owner", "Scope", &owners, st.filter("owner"), "All scopes"),
            menu(
                "priority",
                "Priority",
                &PRIORITIES,
                st.filter("priority"),
                "All priorities",
            ),
        ];
        let [a, b, c, e] = filters;
        if self.window_width < 1100. {
            body = body
                .push(row![a, b].spacing(10))
                .push(row![c, e].spacing(10))
        } else {
            body = body.push(row![a, b, c, e].spacing(10))
        }
        let visible = all
            .iter()
            .enumerate()
            .filter(|(_, v)| st.visible(v, d))
            .collect::<Vec<_>>();
        if visible.is_empty() {
            body = body.push(card(if all.is_empty() {
                column![head("Start your first tracker"),
                    small("Track an achievement, gear set, motif collection, antiquity or zone."),
                    btn("New tracker", Edit(None))].spacing(10)
            } else {
                column![head("No matching trackers"), link("Reset filters", Clear)].spacing(8)
            }));
        }
        for (position, &(i, t)) in visible.iter().enumerate() {
            let p = s(t, "priority");
            let mut line = row![
                head(s(t, "title")).width(Fill),
                crate::typography::label(format!("{p} priority"))
                    .size(crate::typography::px(14))
                    .style(crate::appearance::paint(match p {
                        "High" => iced::color!(0xf09d96),
                        "Low" => MUTED,
                        _ => GOLD,
                    }))
            ]
            .spacing(10)
            .align_y(Alignment::Center);
            if done(t) {
                line = line.push(
                    crate::typography::label(format!("Completed  {}", s(t, "completedAt")))
                        .style(crate::appearance::paint(SAGE))
                        .size(crate::typography::px(14)),
                )
            }
            let mut item = column![
                line,
                small(format!(
                    "{}    ·    {}    ·    {}",
                    s(t, "type"),
                    s(t, "category"),
                    owner(t, d)
                )),
                progress(t)
            ]
            .spacing(11);
            for (m, v) in rows(t, "checklist").iter().enumerate() {
                item = item.push(
                    crate::keys::checkbox(s(v, "title"), v["completed"] == true)
                        .on_toggle(move |_| A(Toggle(i, m)))
                        .text_size(15),
                )
            }
            if !s(t, "notes").trim().is_empty() {
                item = item.push(small(s(t, "notes")))
            }
            let mut controls = row![
                crate::typography::label("Manual")
                    .size(crate::typography::px(14))
                    .style(crate::appearance::paint(MUTED)),
                crate::keys::button(crate::typography::button_text("-1"))
                    .style(button::secondary)
                    .on_press_maybe((manual(t) > 0).then_some(A(Adjust(i, -1)))),
                crate::typography::label(manual(t).to_string()),
                crate::keys::button(crate::typography::button_text("+1"))
                    .style(button::secondary)
                    .on_press(A(Adjust(i, 1))),
                horizontal_space()
            ]
            .spacing(7)
            .align_y(Alignment::Center);
            if position > 0 {
                controls = controls.push(link("Up", Move(i, visible[position - 1].0)))
            }
            if let Some((j, _)) = visible.get(position + 1) {
                controls = controls.push(link("Down", Move(i, *j)))
            }
            item = item.push(
                controls.push(link("Edit", Edit(Some(i)))).push(
                    crate::keys::button(
                        crate::typography::button_text("Delete")
                            .size(crate::typography::px(15))
                            .style(crate::appearance::paint(iced::color!(0xf09d96))),
                    )
                    .style(button::text)
                    .on_press(A(Delete(i))),
                ),
            );
            body = body.push(find::context(card(item),10,s(t,"id"),false))
        }
        body.into()
    }
}
