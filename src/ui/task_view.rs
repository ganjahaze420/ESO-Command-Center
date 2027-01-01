use super::*;
use crate::{
    companions::rows,
    cycles,
    tasks::{Action::*, *},
};
use iced::widget::{column, horizontal_rule, Row};
use Msg::Tracker as T;
fn btn(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t).size(crate::typography::px(15)))
        .padding([8, 11])
        .on_press(T(a))
        .into()
}
fn link(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(T(a))
        .into()
}
fn red(t: &'static str, a: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(t).size(crate::typography::px(15)))
        .style(button::danger)
        .on_press(T(a))
        .into()
}
fn input<'a>(v: &'a str, path: String, hint: &str) -> El<'a> {
    text_input(hint, v)
        .padding(9)
        .size(crate::typography::px(15))
        .on_input(move |s| T(Set(path.clone(), s)))
        .into()
}
fn named<'a>(name: &'static str, body: El<'a>) -> El<'a> {
    column![label(name), body].spacing(5).width(Fill).into()
}
#[derive(Debug, Clone, PartialEq)]
struct OptionLabel(String, String);
impl std::fmt::Display for OptionLabel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
fn picker(
    mut opts: Vec<OptionLabel>,
    key: &str,
    action: impl Fn(String) -> Action + 'static,
) -> El<'static> {
    if !opts.iter().any(|v| v.0 == key) {
        opts.push(OptionLabel(key.into(), key.into()))
    }
    let current = opts.iter().find(|v| v.0 == key).cloned();
    crate::keys::picker(opts, current, move |v| T(action(v.0)))
        .padding(9)
        .width(Fill)
        .text_size(14)
        .into()
}
fn chars(v: &Value, key: &str, editing: bool) -> El<'static> {
    let mut list = vec![OptionLabel("".into(), "All characters".into())];
    list.extend(rows(v, "characters").iter().map(|c| {
        OptionLabel(
            s(c, "id").into(),
            format!("{} ({})", s(c, "name"), s(c, "server")),
        )
    }));
    picker(list, key, move |id| {
        if editing {
            Set("characterId".into(), id)
        } else {
            Character(id)
        }
    })
}
fn gold_menu(t: &Value) -> El<'static> {
    picker(
        [
            ("total", "Total gold"),
            ("bank", "Bank gold"),
            ("netProfit", "Net profit"),
        ]
        .map(|(id, t)| OptionLabel(id.into(), t.into()))
        .to_vec(),
        metric(t),
        |k| Set("economyMetric".into(), k),
    )
}
fn form<'a>(v: &Value, t: &'a Value) -> El<'a> {
    let goal = t["type"] == "goal";
    let eco = economy(t);
    let numeric = eco || t["useNumeric"] == true;
    let f = |k: &str, title: &'static str| named(title, input(s(t, k), k.into(), title));
    let kind = if eco {"gold goal"} else if goal { "long-term goal" } else if t["type"]=="weekly" {"weekly task"} else {"daily task"};
    let heading = format!(
        "{} {}",
        if t["id"].is_null() { "New" } else { "Edit" },
        kind
    );
    let page = if eco {11} else if goal {4} else if t["type"]=="weekly" {3} else {2};
    let mut fields = column![
        widget_heading("Details"),
        f("title", "Title *"),
        f("subtitle", "Description"),
        row![
            if eco {named("Tracking",crate::typography::label("Live ledger").into())} else {named(
                "Category",
                picker(
                    CATEGORIES.into_iter().filter(|&k|!goal || k!="Economy").map(|k| OptionLabel(k.into(), k.into())).collect(),
                    s(t, "category"),
                    |k| Set("category".into(), k)
                )
            )},
            named("Assignment", chars(v, s(t, "characterId"), true))
        ]
        .spacing(12)
    ]
    .spacing(14);
    if !eco {
        fields = fields.push(
            crate::keys::checkbox("Pin to Dashboard", t["pinned"] == true)
                .on_toggle(|b| T(Flag("pinned".into(), b))),
        )
    }
    fields=fields.push(horizontal_rule(1)).push(widget_heading("Progress"));
    if eco {
        fields = fields
            .push(
                row![
                    named("Live economy metric", gold_menu(t)),
                    f("target", "Target gold")
                ]
                .spacing(12),
            )
            .push(
                crate::typography::label("Progress uses transactions in this native workspace.")
                    .style(crate::appearance::paint(MUTED))
                    .size(crate::typography::px(14)),
            )
    } else {
        fields = fields.push(
            crate::keys::checkbox("Track a number", numeric).on_toggle(|b| T(Flag("useNumeric".into(), b))),
        );
        if numeric {
            fields = fields.push(
                row![
                    f("current", "Current"),
                    f("target", "Target"),
                    f("unit", "Unit")
                ]
                .spacing(12),
            )
        }
    }
    if eco {
        fields=fields.push(crate::keys::checkbox("Mark complete permanently",t["completed"]==true)
            .on_toggle(|v|T(Flag("completed".into(),v))))
            .push(crate::typography::label("Otherwise progress follows your balance. Saving a goal does not move gold.").style(appearance::paint(MUTED)));
        return column![editor_heading(page,heading,GOLD),card(fields),editor_actions(T(Cancel),T(Save),true)].spacing(16).into()
    }
    let subs = rows(t, "subtasks");
    let mut steps = column![widget_heading(if goal { "Milestones" } else { "Subtasks" })].spacing(10);
    if numeric && !eco {
        steps=steps.push(crate::typography::label("Set a step’s value to add that amount when checked. Unchecking subtracts it. Zero keeps it independent. Finish all steps and reach the target to complete automatically.").size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)))
    }
    for (i, part) in subs.iter().enumerate() {
        let mut line = Row::new().spacing(6).align_y(Alignment::Center).push(input(
            s(part, "title"),
            format!("/subtasks/{i}/title"),
            "Step name",
        ));
        if numeric && !eco {
            line = line.push(
                container(input(
                    s(part, "contribution"),
                    format!("/subtasks/{i}/contribution"),
                    "Value",
                ))
                .width(90),
            )
        }
        if i > 0 {
            line = line.push(link("Up", Shift(i, i - 1)))
        }
        if i + 1 < subs.len() {
            line = line.push(link("Down", Shift(i, i + 1)))
        }
        steps = steps.push(line.push(link("Remove", DropPart(i))))
    }
    steps = steps.push(btn(
        if goal { "Add milestone" } else { "Add subtask" },
        AddPart,
    ));
    column![editor_heading(page,heading,GOLD),card(fields), card(steps), editor_actions(T(Cancel),T(Save),true)]
        .spacing(14)
        .into()
}
fn task_card<'a>(
    v: &Value,
    t: &'a Value,
    previous: Option<&str>,
    next: Option<&str>,
    collapsed: bool,
    managing: bool,
) -> El<'a> {
    let id = s(t, "id").to_owned();
    let done = completed(v, t);
    let goal = t["type"] == "goal";
    let key = id.clone();
    let mut title = row![
        crate::keys::checkbox(s(t, "title"), done)
            .width(Fill)
            .text_size(18)
            .on_toggle(move |_| T(Done(key.clone()))),
        label(s(t, "category"))
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    {
        if managing {title = title.push(link(
            if t["pinned"] == true { "Unpin" } else { "Pin" },
            Pin(id.clone()),
        ))} else { title=title.push(card_action("Edit",T(Edit(Some(id.clone()))))); }
    }
    let mut body = column![title].spacing(10);
    if !s(t, "subtitle").is_empty() {
        body = body.push(
            crate::typography::label(s(t, "subtitle"))
                .size(crate::typography::px(15))
                .style(crate::appearance::paint(MUTED)),
        )
    }
    let subs = rows(t, "subtasks");
    let numeric = t["useNumeric"] == true || economy(t);
    if numeric || !subs.is_empty() {
        let pct = percent(v, t);
        let mut progress = row![
            meter(pct, SAGE),
            crate::typography::label(format!("{}%", pct.floor()))
                .style(crate::appearance::paint(SAGE))
                .size(crate::typography::px(14))
        ]
        .align_y(Alignment::Center)
        .spacing(12);
        if numeric {
            let line = format!(
                "{} / {} {}",
                amount(v, t)
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "Not set".into()),
                total(t),
                s(t, "unit")
            );
            progress = progress.push(crate::typography::label(line).size(crate::typography::px(15)).style(crate::appearance::paint(GOLD)));
            if !economy(t) && !(goal && done) {
                progress = progress
                    .push(
                        crate::keys::button(
                            crate::typography::button_text(format!("-{}", increment(t))).size(crate::typography::px(15)),
                        )
                        .style(button::secondary)
                        .on_press(T(Adjust(id.clone(), -1))),
                    )
                    .push(
                        crate::keys::button(
                            crate::typography::button_text(format!("+{}", increment(t))).size(crate::typography::px(15)),
                        )
                        .on_press(T(Adjust(id.clone(), 1))),
                    )
            }
        }
        body = body.push(progress)
    }
    if !subs.is_empty() {
        let checked = subs.iter().filter(|sub| sub["completed"] == true).count();
        body = body.push(
            crate::keys::button(
                crate::typography::button_text(format!(
                    "{} steps ({}/{})",
                    if collapsed { "▸" } else { "▾" },
                    checked,
                    subs.len()
                ))
                .size(crate::typography::px(15)),
            )
            .style(button::text)
            .on_press(T(ToggleSteps(id.clone()))),
        );
        if !collapsed {
            body = body.push(horizontal_rule(1));
            for (i, sub) in subs.iter().enumerate() {
                let key = id.clone();
                let n = num(&sub["contribution"]);
                let mut line = row![crate::keys::checkbox(s(sub, "title"), sub["completed"] == true)
                    .size(crate::typography::px(16))
                    .text_size(15)
                    .width(Fill)
                    .on_toggle(move |_| T(Sub(key.clone(), i)))];
                if n > 0 {
                    line = line.push(
                        crate::typography::label(format!("+{n}"))
                            .style(crate::appearance::paint(SAGE))
                            .size(crate::typography::px(14)),
                    )
                }
                body = body.push(container(line).padding([0, 14]))
            }
        }
    }
    let name = rows(v, "characters")
        .iter()
        .find(|c| c["id"] == t["characterId"])
        .map(|c| s(c, "name"))
        .unwrap_or(s(t, "characterName"));
    let mut controls = row![crate::typography::label(if name.is_empty() {
        "All characters".to_owned()
    } else {
        name.to_owned()
    })
    .size(crate::typography::px(14))
    .style(crate::appearance::paint(MUTED))
    .width(Fill)]
    .align_y(Alignment::Center);
    if goal && done {
        controls = controls.push(link("Reopen", Done(id.clone())))
    }
    if managing {
    if let Some(k) = previous {
        controls = controls.push(link("Up", Move(id.clone(), k.into())))
    }
    if let Some(k) = next {
        controls = controls.push(link("Down", Move(id.clone(), k.into())))
    }
    controls=controls.push(card_action("Delete",T(Ask(id))));
    }
    container(body.push(controls))
    .width(Fill)
    .padding(16)
    .style(move |theme| {
        if done {
            surface(theme, crate::appearance::palette(theme).active, SAGE)
        } else {
            surface(theme, PANEL, EDGE)
        }
    })
    .into()
}
impl App {
    pub(super) fn tracker_view(&self) -> El<'_> {
        let st = &self.tasks;
        let v = &self.reference.data;
        if st.leave.is_some() {
            return card(column![
                crate::typography::label("Discard unsaved task changes?").size(crate::typography::px(22)),
                crate::typography::label("You’ll lose your changes to this task and its subtasks."),
                row![
                    crate::keys::button(crate::typography::button_text("Keep editing")).on_press(Msg::KeepTask),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("Discard changes"))
                        .style(button::danger)
                        .on_press(Msg::DiscardTask)
                ].spacing(12)
            ].spacing(16));
        }
        if let Some(d) = &st.draft {
            return form(v, d);
        }
        if let Some(id) = &st.deleting {
            if let Some(t) = rows(v, "items").iter().find(|t| t["id"] == id.as_str()) {
                return card(column![crate::typography::label(format!("Delete “{}”?",s(t,"title"))).style(crate::appearance::paint(GOLD)).size(crate::typography::px(22)),
crate::typography::label(format!("Restore this task, its progress and {} linked steps from Settings → Recently Deleted for 30 days.",rows(t,"subtasks").len())),
row![btn("Cancel",Cancel),horizontal_space(),red("Delete entry",Delete(id.clone()))]].spacing(16));
            }
        }
        let goal = self.page == 4;
        let all = self
            .records(self.page)
            .into_iter()
            .filter(|t| matches_character(t, &st.who))
            .collect::<Vec<_>>();
        let archive = all.iter().filter(|x| completed(v, x)).count();
        let q = st.q.to_lowercase();
        let items = all
            .iter()
            .copied()
            .filter(|t| {
                let done = completed(v, t);
                matches_character(t, &st.who)
                    && (!goal || done == st.archive)
                    && (goal
                        || match st.status.as_str() {
                            "Open" => !done,
                            "Completed" => done,
                            "Pinned" => t["pinned"] == true,
                            _ => true,
                        })
                    && (q.is_empty()
                        || ["title", "subtitle", "category"]
                            .iter()
                            .any(|k| s(t, k).to_lowercase().contains(&q))
                        || rows(t, "subtasks")
                            .iter()
                            .any(|p| s(p, "title").to_lowercase().contains(&q)))
            })
            .collect::<Vec<_>>();
        let mut tools = Row::new().align_y(Alignment::Center).spacing(10);
        if goal {
            tools = tools
                .push(if st.archive {
                    link("Active goals", Archive(false))
                } else {
                    btn("Active goals", Archive(false))
                })
                .push(if st.archive {
                    btn("Archive", Archive(true))
                } else {
                    link("Archive", Archive(true))
                })
                .push(
                    crate::typography::label(format!("{archive} archived"))
                        .size(crate::typography::px(14))
                        .style(crate::appearance::paint(MUTED)),
                )
        } else {
            tools = tools.push(
                crate::typography::label(format!("{} of {} complete", archive, all.len()))
                    .style(crate::appearance::paint(SAGE)),
            )
        }
        tools = tools
            .push(horizontal_space())
            .push(manage_tasks(self.managing_tasks))
            .push(btn(if goal { "New goal" } else { "New task" }, Edit(None)));
        let mut filters = row![
            text_input("Search title or category…", &st.q)
                .padding(9)
                .size(crate::typography::px(15))
                .on_input(|s| T(Search(s))),
            chars(v, &st.who, false)
        ]
        .spacing(10);
        if !goal {
            filters = filters.push(picker(
                ["", "Open", "Completed", "Pinned"]
                    .map(|s| {
                        OptionLabel(
                            s.into(),
                            if s.is_empty() {
                                "All tasks".into()
                            } else {
                                s.into()
                            },
                        )
                    })
                    .to_vec(),
                &st.status,
                Status,
            ))
        }
        let percentage = if all.is_empty() {
            0.0
        } else {
            archive as f32 / all.len() as f32 * 100.0
        };

        let summary = row![
            meter(percentage, SAGE),
            crate::typography::label(format!("{:.0}%", percentage))
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(SAGE))
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let mut body = column![tools, summary, filters].spacing(14);
        if items.is_empty() {
            body = body.push(card(
                crate::typography::label(if goal && st.archive {
                    "No completed goals match this view."
                } else {
                    "No matching entries."
                })
                .style(crate::appearance::paint(MUTED)),
            ))
        }
        // Independent columns prevent tall cards from
        // forcing unrelated cards into synchronized rows.
        let count = if self.window_width >= 1350. { 2 } else { 1 };

        let mut columns: Vec<Column<'_, Msg>> = (0..count)
            .map(|_| Column::new().spacing(14).width(Fill))
            .collect();

        for (i, t) in items.iter().enumerate() {
            let collapsed = v["settings"]["nativeCollapsedTasks"]
                .as_array()
                .map_or(false, |ids| {
                    ids.iter().any(|id| id.as_str() == Some(s(t, "id")))
                });

            let item = task_card(
                v,
                t,
                if i > 0 {
                    Some(s(items[i - 1], "id"))
                } else {
                    None
                },
                items.get(i + 1).map(|t| s(t, "id")),
                collapsed,
                self.managing_tasks,
            );

            let col = i % count;
            let previous = std::mem::replace(&mut columns[col], Column::new());
            columns[col] = previous.push(find::context(item,self.page,s(t,"id"),false));
        }

        let mut layout = Row::new().spacing(14);
        for column in columns {
            layout = layout.push(column);
        }
        body = body.push(layout);
        body.into()
    }

    pub(super) fn dashboard_character_filter(&self) -> El<'_> {
        container(chars(&self.reference.data, &self.tasks.who, false))
            .width(240)
            .into()
    }

    pub(super) fn dashboard_task<'a>(&self, t: &'a Value, pinned: bool) -> El<'a> {
        let id = s(t, "id");
        let data = &self.reference.data;
        let mut line = row![crate::keys::checkbox(s(t, "title"), completed(data, t))
            .width(Fill)
            .on_toggle(move |_| T(Done(id.into())))]
        .align_y(Alignment::Center)
        .spacing(8);
        if pinned {
            line = line.push(link("Unpin", Pin(id.into())));
        }
        let steps = rows(t, "subtasks");
        if steps.is_empty() {
            return line.into();
        }
        let hidden = rows(&data["settings"], "nativeCollapsedDashboardTasks")
            .iter()
            .any(|v| v.as_str() == Some(id));
        let count = steps
            .iter()
            .filter(|step| step["completed"] == true)
            .count();
        let action = if hidden {
            "Show subtasks"
        } else {
            "Hide subtasks"
        };
        let mut list = column![crate::keys::button(
            crate::typography::button_text(format!("{action}  ({count}/{})", steps.len())).size(crate::typography::px(15))
        )
        .padding([3, 7])
                .style(button::text)
        .on_press(T(ToggleDashboardSteps(id.into())))]
        .spacing(7);
        if !hidden {
            for (index, step) in steps.iter().enumerate() {
                list = list.push(
                    crate::keys::checkbox(s(step, "title"), step["completed"] == true)
                        .width(Fill)
                        .size(crate::typography::px(15))
                        .text_size(14)
                        .on_toggle(move |_| T(Sub(id.into(), index))),
                );
            }
        }
        column![
            line,
            container(list).padding(iced::Padding::default().left(24).bottom(4))
        ]
        .spacing(5)
        .into()
    }

    pub(super) fn dashboard_pinned(
        &self,
        kind: &'static str,
        title: &'static str,
        page: usize,
    ) -> El<'_> {
        let v = &self.reference.data;
        let slot = if page==14 {3} else {page-2};
        let done = self.pinned_done[slot];
        let mut group = column![
            widget_title(self.scheme(), page, title),
            row![
                self.dashboard_link(page, "View all"),
                crate::keys::button(crate::typography::button_text("Open").size(crate::typography::px(15)))
                    .padding([3, 9])
                    .style(if done {
                        button::secondary
                    } else {
                        button::primary
                    })
                    .on_press(Msg::PinnedView(slot, false)),
                crate::keys::button(crate::typography::button_text("Completed").size(crate::typography::px(15)))
                    .padding([3, 9])
                    .style(if done {
                        button::primary
                    } else {
                        button::secondary
                    })
                    .on_press(Msg::PinnedView(slot, true))
            ]
            .spacing(5).wrap()
        ]
        .spacing(9);

        let mut n = 0;
        if page==14 {
            use crate::routines::{self,Action::Edit,Edit as Change};
            let board=match routines::board(v){Ok(b)=>b,Err(err)=>return card(group.push(crate::typography::label(err)))};
            for (i,c) in board.iter().enumerate(){
                if !routines::included(v,i){continue}
                let mut first=true;
                for &j in &c.pins {
                    let activity=&c.activities[j];
                    if activity.done!=done {continue}
                    if first {
                        let profile = routines::profile(v, i).map(|(_, p)| p);
                        let name = profile.map(|p| s(p, "name")).filter(|x| !x.is_empty())
                            .unwrap_or(routines::ROSTER[i].1);
                        let mut identity = row![].align_y(Alignment::Center).spacing(8);
                        if let Some(p) = profile {
                            let photo = self.companions.photos.get(s(p, "id"));
                            identity = identity.push(super::companion_view::face(p, photo, 54.));
                        }
                        group = group.push(identity.push(crate::typography::label(name.to_owned())
                            .font(crate::typography::BUTTON).style(appearance::paint(GOLD))));
                        first=false;
                    }
                    group=group.push(row![
                        crate::keys::checkbox(activity.title.clone(),done).width(Fill)
                            .on_toggle(move|on|Msg::Routine(Edit(i,Change::Done(j,on)))),
                        card_action("Unpin",Msg::Routine(Edit(i,Change::Pin(j))))
                    ].spacing(6).align_y(Alignment::Center));
                    n+=1;
                }
            }
        } else {
        for t in rows(v, "items").iter().filter(|t| {
            t["type"] == kind && !economy(t)
                && t["pinned"] == true
                && matches_character(t, &self.tasks.who)
                && completed(v, t) == done
        }) {
            group = group.push(horizontal_rule(1)).push(self.dashboard_task(t, true));
            n += 1;
        }
        }

        if n > 0 {
            group = group.push(crate::typography::label(format!("{n} {}",
                if done { "completed" } else { "remaining" }))
                .size(crate::typography::px(14)).style(appearance::paint(if done { SAGE } else { MUTED })));
        }
        if n == 0 {
            group = group.push(
                crate::typography::label(if done {
                    "Completed pinned tasks will appear here."
                } else {
                    "Pin an unfinished task from the full list to see it here."
                })
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED)),
            );
        }

        card(group)
    }
    pub(super) fn reset_controls(&self) -> El<'_> {
        if !self.store.native {
            return Column::new().into();
        }
        let p = &self.reference.data["settings"];
        let Ok((_, [d, w, h])) = cycles::schedule(p) else {
            return crate::typography::label("Select a supported time zone in setup.").into();
        };
        let mut body = column![
            label("TASK RESETS"),
            crate::typography::label(format!(
                "{}   •   Automatic resets {}",
                setup::zone(p),
                if p["autoReset"] == false { "off" } else { "on" }
            )),
            crate::typography::label(format!(
                "Daily at {d:02}:00    •    Weekly on {} at {h:02}:00",
                setup::DAYS[w as usize]
            ))
            .style(crate::appearance::paint(MUTED))
        ]
        .spacing(12);
        if let Some(i) = self.tasks.reset {
            body=body.push(crate::typography::label(format!("Reset all {} tasks for every character? Progress and subtask checks will clear. Pins and goals stay unchanged.",cycles::KINDS[i])).style(crate::appearance::paint(GOLD))).push(row![btn("Cancel",Cancel),red("Confirm reset",Confirm(i))].spacing(12))
        } else {
            body = body.push(
                row![
                    btn("Reset dailies", Reset(0)),
                    btn("Reset weeklies", Reset(1))
                ]
                .spacing(12),
            )
        }
        card(body)
    }
}
