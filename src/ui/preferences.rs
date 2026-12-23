use super::*;
use crate::appearance::{Action::*, Draft, SCHEMES};
use iced::widget::{column, pick_list};
use Msg::Pref as P;
fn swatches(s: &'static appearance::Scheme) -> El<'static> {
    let mut r = iced::widget::Row::new().spacing(4);
    for c in [s.bg, s.panel, s.primary, s.gold, s.ink] {
        r = r.push(
            container(iced::widget::Space::new(Fill, 13))
                .width(Fill)
                .style(move |_| container::Style {
                    background: Some(c.into()),
                    border: Border {
                        width: 1.,
                        color: s.edge,
                        radius: 3.into(),
                    },
                    ..Default::default()
                }),
        )
    }
    r.width(Fill).into()
}
fn tile(s: &'static appearance::Scheme, active: bool) -> El<'static> {
    let mut title = row![
        crate::typography::button_text(s.name).color(s.ink),
        horizontal_space()
    ]
    .align_y(Alignment::Center);
    if active {
        title = title.push(
            crate::typography::button_text("Selected")
                .size(crate::typography::px(15))
                .color(s.accent),
        )
    }
    crate::keys::button(column![title, swatches(s)].spacing(11))
        .width(Fill)
        .padding(13)
        .on_press(P(Scheme(s.name.into())))
        .style(move |_, status| button::Style {
            background: Some(s.rail.into()),
            text_color: s.ink,
            border: Border {
                color: if active {
                    s.accent
                } else if status == button::Status::Hovered {
                    s.gold
                } else {
                    s.edge
                },
                width: if active { 2. } else { 1. },
                radius: 8.into(),
            },
            ..Default::default()
        })
        .into()
}
fn buttons() -> El<'static> {
    row![
        crate::keys::button(crate::typography::button_text("Cancel"))
            .on_press(P(Cancel))
            .style(button::text),
        crate::keys::button(crate::typography::button_text("Save preferences"))
            .padding([9, 13])
            .on_press(P(Save))
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}
fn title(s: &'static str) -> iced::widget::Text<'static> {
    crate::typography::label(s).size(crate::typography::px(20)).style(appearance::paint(SAGE))
}
fn opt(index: usize, name: &'static str, choices: Vec<String>, value: &str) -> El<'static> {
    column![
        label(name),
        pick_list(choices, Some(value.to_owned()), move |x| P(Set(index, x)))
            .width(Fill)
            .padding(9)
    ]
    .width(Fill)
    .spacing(5)
    .into()
}
impl App {
    pub(super) fn preference_summary(&self) -> El<'_> {
        if !self.store.native {
            return Column::new().into();
        }
        let s = self.scheme();
        card(
            column![
                row![
                    title("Appearance and preferences"),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("Customize"))
                        .padding([9, 15])
                        .on_press(P(Edit))
                ]
                .align_y(Alignment::Center),
                row![
                    crate::typography::label(s.name).size(crate::typography::px(17)),
                    container(swatches(s)).width(165),
                    horizontal_space(),
                    crate::typography::label(if self.compact() {
                        "Compact spacing"
                    } else {
                        "Standard spacing"
                    })
                    .style(appearance::paint(MUTED))
                ]
                .spacing(14)
                .align_y(Alignment::Center),
                crate::typography::label("Color scheme, navigation, regional settings, task resets and celebrations.")
                    .style(appearance::paint(MUTED))
                    .size(crate::typography::px(14))
            ]
            .spacing(12),
        )
    }
    pub(super) fn preferences<'a>(&self, d: &'a Draft) -> El<'a> {
        if d.leave.is_some() {
            return card(
                column![
                    title("Discard unsaved preferences?"),
                    crate::typography::label("Leaving now restores your saved appearance and settings."),
                    row![
                        crate::keys::button(crate::typography::button_text("Keep editing")).on_press(P(Keep)),
                        crate::keys::button(crate::typography::button_text("Discard changes"))
                            .on_press(P(Discard))
                            .style(button::danger)
                    ]
                    .spacing(12)
                ]
                .spacing(16),
            );
        }
        let mut appearance=column![row![title("Color scheme"),horizontal_space(),buttons()].align_y(Alignment::Center),
 crate::typography::label("Select a scheme to preview it. Gear quality, role badges and note formatting keep their colors.").size(crate::typography::px(14)).style(appearance::paint(MUTED))].spacing(12);
        for line in SCHEMES.chunks(if self.window_width >= 1100. { 3 } else { 2 }) {
            let mut r = iced::widget::Row::new().spacing(10);
            for s in line {
                r = r.push(tile(s, s.name == d.name))
            }
            appearance = appearance.push(r)
        }
        appearance = appearance
.push(crate::keys::checkbox("Use hardware acceleration when available", d.acceleration).on_toggle(|x| P(Acceleration(x))))
.push(crate::typography::label("Turn off to draw with the CPU. Save preferences and restart the app to apply.").size(crate::typography::px(14)))
.push(crate::keys::checkbox("Compact sidebar and page margins", d.compact)
                    .on_toggle(|x| P(Compact(x))),
            )
            .push(
                crate::keys::checkbox("Pin Dashboard and Top below the sidebar menu", d.shortcuts)
                    .on_toggle(|x| P(Shortcuts(x))),
            )
            .push(
                crate::keys::checkbox("Float Dashboard and Top at the bottom of the page",d.floating).on_toggle(|x|P(Floating(x))),
            )
            .push(crate::typography::label("Choose one shortcut location or leave both off. Notes uses its own navigation.").size(crate::typography::px(14)).style(appearance::paint(MUTED)))
            .push(
                crate::keys::button(crate::typography::button_text("Restore original appearance"))
                    .style(button::text)
                    .on_press(P(Defaults)),
            );
        let slider = |caption: &'static str, value:u8, min:u8, max:u8, change:fn(u8)->appearance::Action| {
            row![crate::typography::label(caption).width(170), iced::widget::slider(min..=max,value,move |v| P(change(v))).step(5u8).width(Fill),
                crate::typography::label(format!("{value}%")).width(62)].align_y(Alignment::Center).spacing(8)
        };
        appearance=appearance
            .push(slider("Text size",d.text_percent,90,125,TextPercent))
            .push(slider("Interface scale",d.scale,90,125,Scale))
            .push(crate::typography::label("Preview changes here. Document formatting and printed sizes stay the same."))
            .push(crate::keys::checkbox("Remember window size and position",d.remember).on_toggle(|x|P(Remember(x))))
            .push(crate::keys::checkbox("Ask before exiting",d.confirm_exit).on_toggle(|x|P(ConfirmExit(x))));
        let mut sections=column![title("Visible sections"),
            crate::typography::label("Hidden sections keep their data and reset schedules. Related dashboard widgets return when you show the section again.")].spacing(10);
        for (i,key) in SECTIONS.iter().enumerate().filter(|(_,k)|!k.is_empty()) {
            sections=sections.push(crate::keys::checkbox(PAGES[i].0,!d.hidden.iter().any(|k|k==*key))
                .on_toggle(move |v| P(Visible(i,v))));
        }
        sections=sections.push(crate::keys::button(crate::typography::button_text("Show all sections")).on_press(P(ShowAll)));
        let opts = &d.options.options;
        let hours = || (0..24).map(|h| format!("{h:02}:00")).collect();
        let mut zones = setup::ZONES
            .iter()
            .map(|x| setup::Zone(x.0))
            .collect::<Vec<_>>();
        if !zones.iter().any(|x| x.0 == opts[1]) {
            zones.push(setup::Zone(&opts[1]))
        }
        let zone = column![
            label("Time zone"),
            pick_list(zones, Some(setup::Zone(&opts[1])), |x| P(Set(
                1,
                x.0.to_owned()
            )))
            .width(Fill)
            .padding(9)
        ]
        .width(Fill)
        .spacing(5);
        let mut schedule = column![
            title("Server and resets"),
            row![
                opt(0, "Server", vec!["NA".into(), "EU".into()], &opts[0]),
                zone
            ]
            .spacing(12),
            row![
                opt(2, "Daily reset", hours(), &opts[2]),
                opt(
                    3,
                    "Weekly day",
                    setup::DAYS.map(String::from).to_vec(),
                    &opts[3]
                ),
                opt(4, "Weekly reset", hours(), &opts[4])
            ]
            .spacing(12)
        ]
        .spacing(14);
        let toggle = |i: usize, x: &'static str| {
            crate::keys::checkbox(x, d.options.flags[i]).on_toggle(move |b| P(Toggle(i, b)))
        };
        schedule=schedule.push(toggle(0,"Reset daily and weekly tasks automatically")).push(crate::typography::label("Times use the selected time zone. Changing the schedule preserves current progress.").size(crate::typography::px(14)).style(appearance::paint(MUTED)));
        use crate::sounds::Cue;
        let active = crate::sounds::audible(d.options.flags[1], d.volume);
        let help = if !d.options.flags[1] {
            "Enable sound to use the previews."
        } else if d.volume == 0 {
            "Raise the volume to hear previews."
        } else {
            "Fantasy effects are generated on this device."
        };
        let preview = |name: &'static str, cue| {
            crate::keys::button(crate::typography::button_text(name))
                .style(button::secondary)
                .on_press_maybe((active && d.preview(cue)>0).then_some(P(PreviewSound(cue))))
        };
        let effects = column![
            title("Sounds and celebrations"),
            toggle(1, "Enable sound"),
            row![
                label("Volume"),
                iced::widget::slider(0u8..=100, d.volume, |v| P(Volume(v))).width(Fill),
                crate::typography::label(format!("{}%", d.volume)).width(54)
            ]
            .align_y(Alignment::Center)
            .spacing(14),
            slider("Tasks",d.levels[0],0,100,|v|Level(0,v)),
            slider("Goals",d.levels[1],0,100,|v|Level(1,v)),
            slider("Achievements",d.levels[2],0,100,|v|Level(2,v)),
            slider("Economy",d.levels[3],0,100,|v|Level(3,v)),
            crate::typography::label(help).size(crate::typography::px(14)).style(appearance::paint(SAGE)),
            iced::widget::horizontal_rule(1),
            crate::keys::checkbox(
                "Play sounds for task progress and unchecking boxes",
                d.task_sounds
            )
            .on_toggle(|x| P(TaskSounds(x))),
            crate::keys::checkbox(
                "Play sounds for saved Economy transactions",
                d.economy_sounds
            )
            .on_toggle(|x| P(EconomySounds(x))),
            toggle(2, "Play harp and bells when an achievement is completed"),
            toggle(3, "Show confetti on completion"),
            crate::keys::checkbox("Reduce motion (suppress confetti)", d.reduced).on_toggle(|v|P(Reduce(v))),
            slider("Confetti intensity",d.intensity,0,100,Intensity),
            iced::widget::horizontal_rule(1),
            label("PREVIEW SOUNDS"),
            row![
                preview("Task", Cue::Task),
                preview("Subtask", Cue::Step),
                preview("Uncheck", Cue::Undo),
                preview("Goal", Cue::Goal),
                preview("Achievement", Cue::Achievement)
            ]
            .spacing(8),
            row![
                preview("Income", Cue::Income),
                preview("Expense", Cue::Expense),
                preview("Reconcile", Cue::Reconcile),
                preview("Transfer", Cue::Transfer)
            ]
            .spacing(8),
            crate::typography::label("Previews use the selected volume. They leave tasks and balances unchanged.")
                .size(crate::typography::px(14))
                .style(appearance::paint(MUTED))
        ]
        .spacing(12);
        if let Some(g @ 0..=3)=self.finder.group{
            let selected=match g{0=>card(appearance),1=>card(schedule),2=>card(effects),_=>card(sections)};
            return column![selected,buttons()].spacing(16).into()
        }
        column![
            card(appearance),
            card(schedule),
            card(effects),
            card(sections),
            row![horizontal_space(), buttons()]
        ]
        .spacing(16)
        .into()
    }
}
