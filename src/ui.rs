pub(crate) mod find;
mod achievement_view;
mod backup_view;
mod companion_view;
mod craft_view;
mod economy_view;
mod journal_view;
mod maintenance_view;
mod navigation;
mod adventurer;
mod adventures;
mod player_banner;
mod reset_gauge;
mod player_view;
mod version_view;
mod preferences;
mod privacy_view;
mod task_view;
mod session_view;
mod productivity;
mod scenery_view;
mod pocket_view;
use super::*;
use iced::{
    widget::{
        button, column, container, horizontal_space, image, row, scrollable,
        text_input, Column,
    },
    Alignment, Border, Color, Element, Fill, Theme,
};
use serde_json::Value;
const SIDEBAR: f32 = 242.;
const CONTENT_PADDING: u16 = 32;
const GOLD: Color = iced::color!(0xe0b56b);
const SAGE: Color = iced::color!(0xa7c481);
const INK: Color = iced::color!(0xebe4d1);
const MUTED: Color = iced::color!(0xb0ad9b);
const BG: Color = iced::color!(0x121510);
const PANEL: Color = iced::color!(0x1f241c);
const EDGE: Color = iced::color!(0x424b36);
type El<'a> = Element<'a, Msg>;
pub(crate) const SECTIONS: [&str;19] = ["","personal","daily","weekly","goals","","companions","builds","journal","crafting","achievements","economy","notes","","companionDaily","companionJournal","","","adventures"];
pub(crate) const PAGES: [(&str, &str); 19] = [
    ("Dashboard", ""),
    ("My Checklist", ""),
    ("Dailies", "daily"),
    ("Weeklies", "weekly"),
    ("Long-term goals", "goal"),
    ("Characters", "characters"),
    ("Companions", "companions"),
    ("Player builds", "playerBuilds"),
    ("Player Tests", "playerTests"),
    ("Crafting", "research"),
    ("Achievements", "achievements"),
    ("Economy", "transactions"),
    ("Notes", "notes"),
    ("Settings", "settings"),
    ("Companion Dailies", "companionDailies"),
    ("Companion Tests", "companionTests"),
    ("Player", ""),
    ("Companion", ""),
    ("Adventure Journal","adventures"),
];
#[cfg(test)]
pub fn theme() -> Theme {
    crate::appearance::SCHEMES[0].theme()
}
fn surface(theme: &Theme, c: Color, edge: Color) -> container::Style {
    let p = crate::appearance::palette(theme);
    let c = p.map(c);
    let edge = p.map(edge);
    container::Style {
        background: Some(c.into()),
        border: Border {
            width: 1.,
            color: edge,
            radius: 9.into(),
        },
        ..Default::default()
    }
}
// One visual language for card actions, including hover and keyboard focus.
fn card_action(label: &'static str, msg: Msg) -> El<'static> {
    let caption=crate::typography::button_text(label).size(crate::typography::px(15));
    let content:El<'static>=if label=="Edit plan"{
        row![image(navigation::ledger(navigation::Ledger::Pencil,GOLD)).width(18).height(18),caption].spacing(7).align_y(Alignment::Center).into()
    }else{caption.into()};
    crate::keys::button(content)
        .padding([6, 10])
        .style(move |theme: &Theme, status| {
            let p = appearance::palette(theme);
            let tint = match label {
                "Delete" => iced::color!(0xff9d94),
                "Favorite" | "Unfavorite" => p.gold,
                "Compare" | "Duplicate" => iced::color!(0xc5b4f8),
                "Edit" | "Edit profile" => iced::color!(0x95ccff),
                _ => p.accent,
            };
            let tint = p.foreground(tint);
            let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if hot { tint } else { Color { a: 0.11, ..tint } }.into()),
                text_color: if hot && p.light() {
                    Color::WHITE
                } else if hot {
                    iced::color!(0x080e16)
                } else {
                    tint
                },
                border: Border {
                    color: Color {
                        a: if hot { 1. } else { 0.65 },
                        ..tint
                    },
                    width: 1.,
                    radius: 6.into(),
                },
                ..Default::default()
            }
        })
        .on_press(msg)
        .into()
}
fn meter<'a>(value: f32, color: Color) -> El<'a> {
    let pct = value.clamp(0., 100.);
    iced::widget::progress_bar(0.0..=100., pct).height(12)
        .style(move |theme| {
            let p = appearance::palette(theme);
            iced::widget::progress_bar::Style {
                background: p.edge.into(),
                bar: p.foreground(if pct >= 100. { SAGE } else { color }).into(),
                border: Border { radius: 4.into(), ..Default::default() },
            }
        }).into()
}

fn widget_title(scheme: &appearance::Scheme, page: usize, name: &'static str) -> El<'static> {
    row![
        image(navigation::icon(page, scheme.gold)).width(20).height(20),
        widget_heading(name).width(Fill)
    ].spacing(9).align_y(Alignment::Center).width(Fill).into()
}

fn card<'a>(body: impl Into<El<'a>>) -> El<'a> {
    if scenery_view::FLAT.with(|f|f.get()){return container(body).width(Fill).padding(16).into()}
    container(body)
        .width(Fill)
        .style(|theme| container::Style {
            shadow: iced::Shadow {
                color: Color { a: if appearance::palette(theme).light() { 0.07 } else { 0.18 }, ..Color::BLACK },
                offset: iced::Vector::new(0., 2.),
                blur_radius: 5.,
            },
            ..surface(theme, PANEL, EDGE)
        })
        .padding(16)
        .into()
}
fn heading(s: &str) -> iced::widget::Text<'_> {
    crate::typography::label(s)
        .size(crate::typography::px(42))
        .font(crate::typography::HEADING)
        .style(crate::appearance::paint(INK))
}
fn label(s: &str) -> iced::widget::Text<'_> {
    crate::typography::label(s).size(crate::typography::px(13)).style(crate::appearance::paint(GOLD))
}
fn widget_heading(title: &str) -> iced::widget::Text<'_> {
    crate::typography::label(title)
        .font(crate::typography::HEADING)
        .size(crate::typography::px(25))
        .style(appearance::paint(INK))
}

fn editor_heading(page: usize, title: impl Into<String>, color: Color) -> El<'static> {
    row![image(navigation::icon(page,color)).width(30).height(30),
        crate::typography::label(title.into()).font(crate::typography::HEADING).size(crate::typography::px(26))]
        .align_y(Alignment::Center).spacing(12).into()
}

fn editor_actions(cancel: Msg, save: Msg, enabled: bool) -> El<'static> {
    row![horizontal_space(),card_action("Cancel",cancel),
        crate::keys::button(crate::typography::button_text("Save changes"))
            .padding([9,18]).on_press_maybe(enabled.then_some(save))]
        .spacing(14).align_y(Alignment::Center).into()
}

fn manage_tasks(active: bool) -> El<'static> {
    card_action(if active {"Done managing"} else {"Manage"}, Msg::ManageTasks)
}

fn ornament() -> El<'static> {
    let line = || container(horizontal_space()).height(1).width(Fill)
        .style(|theme| {
            let mut gold = appearance::palette(theme).gold;
            gold.a = 0.84;
            container::Style { background: Some(gold.into()), ..Default::default() }
        });
    row![line(), crate::typography::label("◇").size(14).style(appearance::paint(GOLD)), line()]
        .spacing(6).align_y(Alignment::Center).into()
}

fn destination(page: usize, title: &'static str, color: Color, compact: bool) -> El<'static> {
    let side: u16 = if compact { 18 } else { 25 };
    row![
        image(navigation::icon(page, color)).width(side).height(side),
        crate::typography::button_text(title).size(crate::typography::px(if page==18 {15} else if compact { 16 } else { 18 }))
    ]
    .spacing(if compact { 7 } else { 10 })
    .align_y(Alignment::Center)
    .into()
}

impl App {
    fn dashboard_link(&self, page: usize, title: &'static str) -> El<'static> {
        crate::keys::button(destination(page, title, self.scheme().accent, self.compact()))
            .padding(if self.compact() { [4, 6] } else { [7, 8] })
            .style(button::text)
            .on_press(Msg::Page(page))
            .into()
    }
}

fn nav(i: usize, active: bool, compact: bool, scheme: &appearance::Scheme, overdue:usize) -> El<'static> {
    let tint = if active { scheme.accent } else { scheme.gold };
    let mut content=destination(i,PAGES[i].0,tint,compact);
    if overdue>0 {
        // Reuse the existing one-second UI tick. Only the badge background changes.
        let pulse = if active { 0.0 } else {
            [0.0, 0.5, 1.0, 0.5][chrono::Utc::now().timestamp().rem_euclid(4) as usize]
        };
        let badge=container(crate::typography::label(overdue.to_string())
            .size(crate::typography::px(15)).style(appearance::paint(iced::color!(0xff9d94))))
            .padding([2,7]).style(move|theme|{
                let mut color=appearance::palette(theme).foreground(iced::color!(0xff9d94));
                color.a = 0.07 + 0.16 * pulse;
                container::Style{background:Some(color.into()),border:Border{radius:12.into(),..Default::default()},..Default::default()}
            });
        content=row![content,horizontal_space(),badge].spacing(4).align_y(Alignment::Center).into();
    }
    let marker = container(horizontal_space()).width(4).height(if compact { 18 } else { 28 })
        .style(move |theme| container::Style {
            background: active.then(|| appearance::palette(theme).gold.into()),
            border: Border { radius: 2.into(), ..Default::default() },
            ..Default::default()
        });
    crate::keys::button(row![marker, content].spacing(8).align_y(Alignment::Center))
        .width(Fill)
        .padding([if compact { 3 } else { 7 }, 6])
        .on_press(Msg::Page(i))
        .style(move |theme, status| {
            let p = crate::appearance::palette(theme);
            let hover = status == button::Status::Hovered;
            button::Style {
                background: Some(
                    if active {
                        p.active
                    } else if hover {
                        p.panel
                    } else {
                        Color::TRANSPARENT
                    }
                    .into(),
                ),
                text_color: if active { p.accent } else { p.ink },
                border: Border {
                    radius: 7.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .into()
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn describe(v: &Value) -> (String, String) {
    let title = [
        "title",
        "name",
        "target",
        "description",
        "item",
        "category",
        "trait",
        "kind",
    ]
    .iter()
    .find_map(|k| v[*k].as_str().filter(|t| !t.is_empty()))
    .unwrap_or("Untitled");
    let mut details = Vec::new();
    for k in [
        "className",
        "server",
        "role",
        "weapon",
        "characterName",
        "status",
        "category",
        "subtitle",
        "kind",
        "amount",
        "account",
        "fromAccount",
        "toAccount",
        "craft",
        "trait",
        "testType",
        "updatedAt",
    ] {
        let val = &v[k];
        let t = if val.is_number() {
            val.to_string()
        } else {
            s(v, k).to_string()
        };
        if !t.is_empty() && t != title {
            details.push(t)
        }
    }
    if let Some(b) = v["builds"].as_array() {
        details.push(format!("{} builds", b.len()));
        if let Some(a) = b
            .iter()
            .find(|a| a["id"] == v["activeBuildId"] && a["id"].is_string())
        {
            details.push(format!("Active · {}  {}", s(a, "name"), s(a, "weapon")))
        }
    }
    if let Some(done) = v["completed"].as_bool() {
        details.push(if done { "Complete" } else { "Open" }.into())
    }
    (title.to_owned(), details.join("   ·   "))
}
impl App {
    fn records(&self, i: usize) -> Vec<&Value> {
        let key = PAGES[i].1;
        match i {
            2..=4 => self
                .reference
                .rows("items")
                .iter()
                .filter(|v| s(v, "type") == key && !tasks::economy(v))
                .collect(),
            _ => self.reference.rows(key).iter().collect(),
        }
    }
    pub fn view(&self) -> El<'_> {
        let percent=self.prefs.as_ref().map_or_else(||appearance::percent(&self.reference.data["settings"],"uiText"),|d|d.text_percent);
        crate::typography::with_size(percent, || self.sized_view())
    }
    fn sized_view(&self) -> El<'_> {
        if self.exit_prompt.is_some() {
            return container(card(column![heading("Exit ESO Command Center?"),
                crate::typography::label("Close the window or return to your workspace."),
                row![crate::keys::button(crate::typography::button_text("Keep using the app")).on_press(Msg::ExitDecision(false)),
                crate::keys::button(crate::typography::button_text("Exit")).style(button::secondary).on_press(Msg::ExitDecision(true))].spacing(12)].spacing(16).max_width(520))).center(Fill).into();
        }
        if self.maintenance.active() {
            return self.maintenance_view();
        }
        if self.privacy.active() {
            return self.privacy_view();
        }
        if self.pocket.full.is_some(){return crate::keys::screen(self.pocket_view(),false)}
        if self.finder.open {return crate::keys::screen(self.find_view(),true)}
        if self.page==18 && self.adventures.viewer{
            if let Some(view)=self.photo_viewer(){return crate::keys::screen(view,false)}
        }
        let base = crate::keys::screen(self.base_view(),false);
        if let Some(at) = self.achievements.celebration {
            return iced::widget::stack![
                base,
                achievement_view::confetti(at.elapsed().as_secs_f32(),appearance::intensity(&self.reference.data["settings"]))
            ]
            .width(Fill)
            .height(Fill)
            .into();
        }
        base
    }
    fn base_view(&self) -> El<'_> {
        if self.setup.is_some()
            && (self.backups.prompt.is_some()
                || self.backups.busy
                || self.backups.pending.is_some())
        {
            return scrollable(container(self.backups_panel()).padding(32).max_width(920)).into();
        }
        if let Some(w) = &self.setup {
            return self.setup_view(w);
        }
        let mut menu = column![].spacing(if self.compact() { 2 } else { 3 });
        let mut previous_group = "";
        let native_menu=[0,1,16,17,2,3,4,9,10,11,12,18,13];
        let sample_menu=[0,1,2,3,4,5,6,7,8,9,10,11,12,13];
        let order:&[usize]=if self.store.native {&native_menu}else{&sample_menu};
        for &i in order {
            if i==17 && [6,14,15].iter().all(|&p|self.section_hidden(p)){continue}
            if i>=14 && !self.store.native {continue}
            if (i == 5 && self.store.native) || self.section_hidden(i) {
                continue;
            }
            // Resolve groups after filtering so hiding the first page never
            // leaves an empty group or removes the next visible page's label.
            let group = navigation::group(i, self.store.native);
            if group != previous_group {
                menu = menu.push(container(crate::typography::label(group)
                    .size(crate::typography::px(13))
                    .font(crate::typography::BUTTON)
                    .style(appearance::paint(MUTED)))
                    .padding([if self.compact() { 3 } else { 6 }, 10]));
                previous_group = group;
            }
            let active=i==self.page || (i==16 && matches!(self.page,5|7|8)) || (i==17 && matches!(self.page,6|14|15));
            menu = menu.push(nav(i, active, self.compact(), self.scheme(),if i==1 {self.overdue_count()}else{0}))
        }
        let mut rail_body = column![
            row![
                image(navigation::ledger(navigation::Ledger::Compass,self.scheme().gold)).width(66).height(66),
                crate::typography::label("ESO\nCommand\nCenter")
                    .font(crate::typography::HEADING).size(crate::typography::px(23))
            ]
            .align_y(Alignment::Center)
            .spacing(10),
            find::control(),
            scrollable(menu).height(Fill)
        ]
        .spacing(if self.compact() { 9 } else { 18 });
        if self.shortcuts() && self.page != 12 {
            rail_body = rail_body.push(
                row![
                    crate::keys::button(destination(0, "Dashboard", self.scheme().theme().extended_palette().secondary.base.text, self.compact()))
                        .on_press(Msg::Page(0))
                        .style(button::secondary),
                    crate::keys::button(crate::typography::button_text("Top"))
                        .on_press(Msg::Pref(appearance::Action::Top))
                        .style(button::text)
                ]
                .spacing(10),
            );
        }
        let art=&self.reference.data["settings"]["dashboardArt"];
        let wallpaper=if self.page==0 && self.store.native && !self.play.open && self.scenery.editor.is_none(){
            scenery_view::wallpaper(self).sharp
        }else{None};
        let translucent=wallpaper.is_some() && art["rail"]==true;
        let rail = container(rail_body)
            .padding(16)
            .width(SIDEBAR)
            .height(Fill)
            .style(move |theme| container::Style {
                background: Some(Color{a:if translucent{0.82}else{1.},..appearance::palette(theme).rail}.into()),
                ..Default::default()
            });
        if self.page == 12 {
            if let Some(ed) = &self.editor {
                let page = ed.themed_view(self.scheme().light()).map(Msg::Notes);
                if ed.focused() {return page}
                if self.window_width < 1300. {
                    return column![find::control(),page].into();
                }
                return row![rail, page].into();
            }
        }
        let in_session=self.page==0 && self.store.native && self.play.open;
        let mut header = row![heading(if in_session {if self.play.draft.is_some() {"Edit session plan"} else if self.play.recap.is_some() {"Session recap"} else {"Today’s Session"}}else{PAGES[self.page].0})].align_y(Alignment::Center);

        if in_session && self.play.draft.is_none() && self.play.recap.is_none() && self.reference.data["playSessions"]["active"].is_object() && self.play.fight.is_none(){
            header=header.push(horizontal_space()).push(card_action("Edit plan",Msg::Session(session::Action::Edit)));
        }
        if in_session {
            header=header.push(if self.play.draft.is_none() && self.play.recap.is_none() && self.reference.data["playSessions"]["active"].is_object() && self.play.fight.is_none(){iced::widget::Space::with_width(8)}else{horizontal_space()}).push(card_action("Dashboard",Msg::Session(session::Action::Open(false))));
        } else if self.page==0 && self.store.native && self.scenery.editor.is_none() {
            header=header.push(horizontal_space()).push(card_action(
                if self.dashboard_customizing {"Done customizing"} else {"Customize"},
                Msg::Tracker(tasks::Action::DashboardCustomize)));
        }
        if self.page==0 && (!in_session || self.window_width>=1150.) && self.store.native && !self.dashboard_customizing && self.scenery.editor.is_none() &&
            self.play.draft.is_none() && self.play.recap.is_none() && !self.play.confirm && self.play.deleting.is_none(){
            header=header.push(iced::widget::Space::with_width(8)).push(card_action("Compact",Msg::Pocket(pocket::Action::Open)));
        }
        if self.page==16 && self.store.native && self.player_art.draft.is_none() && !self.reference.rows("characters").is_empty(){
            header=header.push(horizontal_space()).push(self.player_picker());
        }
        if self.page==18 && self.adventures.draft.is_none() && self.adventures.detail.is_none(){
            header=header.push(horizontal_space()).push(adventures::new_button());
        }
        if self.page==17 && self.store.native && !self.section_hidden(6) {
            header=header.push(horizontal_space()).push(adventurer::companion_picker(&self.reference.data,&self.companions.featured));
        }
        if self.store.native && matches!(self.page,5|6|7|8|14|15) {
            let parent=if matches!(self.page,6|14|15){17}else{16};
            header=header.push(horizontal_space()).push(self.dashboard_link(parent,if parent==17{"Companion"}else{"Player"}));
        }
        if !self.store.native && !matches!(self.page, 1 | 13) {
            header = header
                .push(horizontal_space())
                .push(label("SAMPLE DATA   /   READ ONLY"));
        }
        let mut main = column![column![header, ornament()].spacing(3)]
            .spacing(if self.compact() { 10 } else { 16 });
        if self.section_hidden(self.page){
            main=main.push(crate::typography::label("Hidden from navigation. Restore this section in Settings → Visible sections."));
        }
        if !self.error.is_empty() {
            main = main.push(crate::typography::label(format!("Error · {}", self.error)).style(appearance::paint(iced::color!(0xff9d94))))
        }
        if !self.store.notice.is_empty() {
            main = main.push(container(row![
                label("NOTICE"),
                crate::typography::label(&self.store.notice).width(Fill)
            ].spacing(12).align_y(Alignment::Center)).width(Fill).padding([9, 12])
                .style(|theme| surface(theme, PANEL, EDGE)))
        }
        main = main.push(match self.page {
            0|13 if self.scenery.editor.is_some()=>self.art_settings(self.scenery.editor.as_ref().unwrap()),
            0 if in_session => self.session_view(),
            0 => self.dashboard(),
            1 => self.checklist(),
            2..=4 if self.store.native => self.tracker_view(),
            5 if self.store.native => column![
                crate::keys::button(crate::typography::button_text("Back to Settings"))
                    .style(button::text)
                    .on_press(Msg::Page(13)),
                self.characters()
            ]
            .spacing(12)
            .into(),
            6|7 if self.store.native && self.versions.is_some()=>self.version_view(),
            6 if self.store.native => self.companion_view(),
            7 if self.store.native => self.player_view(),
            8 | 15 if self.store.native => self.journal_view(),
            14 if self.store.native => self.routine_panel(false),
            18 if self.store.native => self.adventure_view(),
            16 | 17 if self.store.native => self.section_home(self.page==17),
            10 if self.store.native => self.achievement_view(),
            9 if self.store.native => self.craft_view(),
            11 if self.store.native => self.economy_view(),
            13 => self.settings(),
            _ => self.catalog(),
        });
        let floating = self.floating()
            && self.backups.prompt.is_none()
            && !self.backups.busy
            && self.backups.pending.is_none();
        if floating && !in_session {
            main = main.push(iced::widget::Space::with_height(58))
        }
        let narrow=self.window_width < if in_session { 860. } else { 940. };
        let page = scrollable(
            container(main)
                .padding([if self.compact() { 12 } else { 16 }, if self.compact() { 16 } else { CONTENT_PADDING }])
                .width(if narrow {iced::Length::Fixed(680.)}else{Fill}),
        )
        .direction(if narrow{scrollable::Direction::Both{vertical:Default::default(),horizontal:Default::default()}}else{scrollable::Direction::default()})
        .id(scrollable::Id::new("main"))
        .width(Fill)
        .height(Fill);
        // Keep the stopwatch outside the scrolling form, even on Review.
        let page: El<'_> = if self.store.native && matches!(self.page,8|15)
            && self.journal.editing() && self.journal.ask.is_none() {
            column![self.encounter_timer(),page].width(Fill).height(Fill).into()
        } else { page.into() };

        let navigation = container(
            row![
                crate::keys::button(destination(0, "Dashboard", self.scheme().theme().extended_palette().primary.base.text, self.compact())).on_press(Msg::Page(0)),
                crate::keys::button(crate::typography::button_text("Go to top"))
                    .style(button::secondary)
                    .on_press(Msg::Pref(appearance::Action::Top))
            ]
            .spacing(8),
        )
        .padding(7)
        .style(|theme| surface(theme, PANEL, EDGE));
        // Keep navigation reachable without covering session actions or the notes caret.
        let page:El<'_>=if floating {
            let bar=container(navigation).padding([6,12]).width(Fill).align_x(Alignment::Center);
            if in_session || self.page==18 {
                column![page,bar].width(Fill).height(Fill).into()
            } else {
                let overlay=bar.padding(12).height(Fill).align_y(Alignment::End);
                iced::widget::stack![page,overlay].width(Fill).height(Fill).into()
            }
        }else{page};
        if in_session && self.play.focus{return page}
        if let Some(h)=wallpaper{
            let background=iced::widget::stack![
                image(h).width(Fill).height(Fill).content_fit(iced::ContentFit::Cover),
                scenery_view::shade(scenery::number(art,"dim",28,0,85))
            ].width(Fill).height(Fill);
            if translucent{return iced::widget::stack![background,row![rail,page]].width(Fill).height(Fill).into()}
            return row![rail,iced::widget::stack![background,page].width(Fill).height(Fill)].into()
        }
        row![rail,page].into()
    }

    fn character_overview(&self) -> El<'_> {
        let v = &self.reference.data;
        let mut body = column![widget_title(self.scheme(), 5, "Character overview")].spacing(9);
        let mut shown = 0;
        for c in self
            .reference
            .rows("characters")
            .iter()
            .filter(|c| self.tasks.who.is_empty() || c["id"] == self.tasks.who)
        {
            if shown == 3 {
                body = body.push(crate::typography::label("Select a character above to see their build.").size(crate::typography::px(14)));
                break;
            }
            if shown > 0 {
                body = body.push(iced::widget::horizontal_rule(1))
            }
            shown += 1;
            let details = ["className", "role", "server"]
                .map(|k| s(c, k))
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join("  •  ");
            body = body.push(crate::typography::label(s(c, "name")).size(crate::typography::px(18)).style(appearance::paint(GOLD)));
            if !details.is_empty() {
                body = body.push(crate::typography::label(details).size(crate::typography::px(14)).style(appearance::paint(MUTED)))
            }
            if self.section_hidden(7){continue}
            let id = player::active_id(v, c);
            if let Some(build) = self
                .reference
                .rows("playerBuilds")
                .iter()
                .find(|b| !id.is_empty() && b["id"] == id && b["characterId"] == c["id"])
            {
                body = body.push(
                    crate::keys::button(
                        crate::typography::button_text(format!(
                            "Active build   ·   {}",
                            s(build, "name")
                        ))
                        .size(crate::typography::px(15)),
                    )
                    .style(button::secondary)
                    .on_press(Msg::ActiveBuild(id.into())),
                )
            } else {
                body = body.push(
                    crate::typography::label("No active build")
                        .size(crate::typography::px(14))
                        .style(appearance::paint(MUTED)),
                )
            }
        }
        if shown == 0 {
            body = body.push(crate::typography::label("Add a character or change the Dashboard filter.").style(appearance::paint(MUTED)))
        }
        card(
            body.push(
                self.dashboard_link(5, "Manage characters"),
            ),
        )
    }

    fn section_home(&self, companion:bool)->El<'static> {
        use crate::typography::{label as text,px};
        let data=&self.reference.data;
        let accent=self.scheme().gold;
        let wide = self.window_width >= 1210. && px(16) <= 18.;
        let tile=|page:usize,name:&'static str,description:&'static str,summary:String|->El<'static>{
            let mut label=column![
                text(name).font(crate::typography::HEADING).size(px(if wide {23} else {21})),
                text(summary).size(px(17)).style(appearance::paint(INK))
            ].spacing(6).width(Fill);
            if page == 14 {
                if let Ok(cards) = routines::board(data) {
                    let (done,total) = cards.iter().enumerate().filter(|(i,_)| routines::included(data,*i))
                        .map(|(_,c)|c.progress()).fold((0,0),|(a,b),(x,y)|(a+x,b+y));
                    label=label.push(meter(100. * done as f32 / total.max(1) as f32, SAGE));
                }
            }
            let content=row![image(navigation::icon(page,accent)).width(48).height(48),
                label, text("›").size(px(32)).style(appearance::paint(GOLD))]
                .align_y(Alignment::Center).spacing(13).width(Fill);
            let content = iced::widget::tooltip(container(content).center_y(if wide {104} else {68}),
                text(description),iced::widget::tooltip::Position::Bottom).style(container::rounded_box);
            crate::keys::button(content).width(Fill).padding(14).on_press(Msg::Page(page))
                .style(|theme,status|{
                    let p=appearance::palette(theme);
                    let over=matches!(status,button::Status::Hovered|button::Status::Pressed);
                    button::Style{
                        background:Some(if over {p.active}else{p.panel}.into()),
                        border:Border{width:1.,radius:12.into(),color:if over {p.accent}else{p.map(EDGE)}},
                        text_color:p.ink,..Default::default()
                    }
                }).into()
        };
        let mut body=Column::new().spacing(16);
        let (primary,second,tests)=if companion {(6,14,15)}else{(7,5,8)};
        if let Some(profile) = self.featured_profile(companion) {
            body = body.push(profile);
        }
        if !companion {
            if let Some(settings)=self.banner_controls(){
                body=body.push(settings);
                if self.player_art.draft.is_some(){return body.into()}
            }
        }
        let mut pair=Vec::new();
        if !self.section_hidden(primary) {
            pair.push(if companion {
                tile(6,"Roster & Builds","Choose a companion to review rapport, gear, skills and saved builds.",
                    format!("{} companions",self.records(6).len()))
            }else{
                tile(7,"Player builds","Plan equipment and skill bars or change a character’s active build.",
                    format!("{} builds",self.records(7).len()))
            });
        }
        if !self.section_hidden(second){
            pair.push(if companion {
                let status=crate::routines::board(data).map(|cards|{
                    let (done,total)=cards.iter().enumerate().filter(|(i,_)|crate::routines::included(data,*i))
                        .map(|(_,c)|c.progress()).fold((0,0),|(a,b),(x,y)|(a+x,b+y));
                    format!("{done} / {total} activities")
                }).unwrap_or_else(|_|"Review routines".into());
                tile(14,"Companion Dailies","Check off activities and pin favorites to the Dashboard.",status)
            }else{
                tile(5,"Characters","Manage character profiles and classes.",format!("{} characters",self.records(5).len()))
            });
        }
        if !self.section_hidden(tests){
            pair.push(tile(tests,PAGES[tests].0,if companion {"Record an encounter and compare companion behavior."}
                else {"Log performance and compare player builds."},format!("{} tests",self.records(tests).len())));
        }
        if wide && !pair.is_empty() {
            body=body.push(iced::widget::Row::with_children(pair).spacing(16));
        }else{for item in pair {body=body.push(item);}}
        if !self.section_hidden(tests) {
            if let Some(report) = self.latest_report(companion) {
                body = body.push(report);
            }
        }
        body.into()
    }

    fn dashboard(&self) -> El<'_> {
        use crate::dashboard as dash;

        let d = &self.reference.data;
        let settings = &d["settings"];
        let order = dash::order(settings);
        let mut body = Column::new().spacing(16);

        let free=self.store.native && settings["freeDashboard"]==true;
        let cfg=&settings["dashboardArt"];
        let aligned=!free && settings["nativeDashboardRows"]!=false;
        let pic=scenery_view::wallpaper(self);
        let zone = setup::zone(settings);
        let server = s(settings, "server");
        let mut toolbar = row![crate::typography::label(format!("{}   ·   {zone}",
            if server.is_empty() { "NA" } else { server })).style(appearance::paint(MUTED))]
            .align_y(Alignment::Center).spacing(12);
        if self.store.native {
            toolbar=toolbar.push(card_action(if d["playSessions"]["active"].is_object() {"Resume session"}else{"Start session"},Msg::Session(session::Action::Open(true)))).push(self.dashboard_character_filter());
            if free{
                toolbar=toolbar.push(card_action(if self.scenery.fallback{"Return to layout"}else{"List view"},Msg::Scene(scenery::Action::ToggleFallback)));
            }
            if !aligned{toolbar=toolbar.push(card_action("Aligned rows",Msg::Tracker(tasks::Action::DashboardRows(true))))}
            if aligned || free{toolbar=toolbar.push(card_action("Custom grid",Msg::Tracker(tasks::Action::DashboardRows(false))))}
            if !free{toolbar=toolbar.push(card_action("Freeform",Msg::Scene(scenery::Action::Free(true))))}
            if self.dashboard_customizing{toolbar=toolbar.push(card_action("Appearance",Msg::Scene(scenery::Action::Settings)))}
        }
        let toolbar=toolbar.wrap();
        if pic.sharp.is_some(){
            body=body.push(container(toolbar).padding(8).width(Fill).style(|theme|{
                let mut base=appearance::palette(theme).panel;
                base.a=0.82;
                container::Style{background:Some(base.into()),border:Border{radius:10.into(),..Default::default()},..Default::default()}
            }));
        }else{body=body.push(toolbar);}
        if self.store.native && self.dashboard_customizing && aligned {
            body=body.push(crate::typography::label("Aligned rows group key widgets automatically. Switch to Custom grid to use your saved positions and widths.").style(appearance::paint(MUTED)));
        }

        if free && self.dashboard_customizing{
            body=body.push(self.free_controls());
        }else if self.store.native && self.dashboard_customizing {
            let mut panel = column![
                crate::typography::label("Customize Dashboard").size(crate::typography::px(21)).style(crate::appearance::paint(SAGE)),
                crate::typography::label(
                    "Move: drag the grip. Resize: drag the arrow. Esc cancels. Widgets automatically fill available space."
                )
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED))
            ]
            .spacing(10);

            for (index, key) in order.iter().enumerate() {
                if dash::section_hidden(settings,key) {continue;}
                let name = dash::WIDGETS
                    .iter()
                    .find(|w| w.0 == key.as_str())
                    .map(|w| w.1)
                    .unwrap_or("Widget");

                let width = self
                    .dashboard_resize
                    .as_ref()
                    .filter(|r| &r.key == key)
                    .map(|r| r.preview)
                    .unwrap_or_else(|| dash::size(settings, key));
                let size_name = dash::size_name(width);

                let k = key.clone();
                let mut controls = row![
                    crate::keys::checkbox(name, dash::visible(settings, key))
                        .width(Fill)
                        .on_toggle(move |b| Msg::Tracker(tasks::Action::Widget(k.clone(), b))),
                    crate::typography::label(size_name).width(100)
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                for (caption, target, enabled) in [
                    ("−", width.saturating_sub(1), width > 1),
                    ("+", width + 1, width < 4),
                ] {
                    let mut control = crate::keys::button(crate::typography::button_text(caption));
                    if enabled {
                        control = control
                            .on_press(Msg::Tracker(tasks::Action::WidgetSize(key.clone(), target)));
                    }
                    controls = controls.push(control);
                }

                for (caption, direction, enabled) in
                    [("↑", -1, index > 0), ("↓", 1, index + 1 < order.len())]
                {
                    let mut control = crate::keys::button(crate::typography::button_text(caption));
                    if enabled {
                        control = control.on_press(Msg::Tracker(tasks::Action::WidgetMove(
                            key.clone(),
                            direction,
                        )));
                    }
                    controls = controls.push(control);
                }

                panel = panel.push(controls);
            }

            if self.dashboard_reset_pending {
                panel = panel.push(
                    crate::typography::label("Restore default widget visibility, sizes and order? Your workspace data will not be deleted.")
                        .style(crate::appearance::paint(GOLD))
                ).push(row![
                    crate::keys::button(crate::typography::button_text("Cancel")).on_press(Msg::Tracker(
                        tasks::Action::DashboardResetCancel
                    )),
                    crate::keys::button(crate::typography::button_text("Restore defaults")).on_press(
                        Msg::Tracker(
                            tasks::Action::DashboardResetConfirm
                        )
                    )
                ].spacing(10));
            } else {
                panel = panel.push(
                    crate::keys::button(crate::typography::button_text("Restore default layout"))
                        .style(button::text)
                        .on_press(Msg::Tracker(tasks::Action::DashboardResetRequest)),
                );
            }

            if self.dashboard_dragging.is_some() {
                panel = panel.push(
                    row![
                        crate::typography::label("Drag active: release over another widget handle.")
                            .style(crate::appearance::paint(GOLD)),
                        horizontal_space(),
                        crate::keys::button(crate::typography::button_text("Cancel drag"))
                            .on_press(Msg::DashboardDragCancel)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
            }

            let resize_status = self
                .dashboard_resize
                .as_ref()
                .map(|r| format!("Widget width  ·  {}", dash::size_name(r.preview)))
                .unwrap_or_else(|| format!("Window  {:.0} × {:.0}   ·   {} columns   ·   Changes save automatically", self.window_width,self.window_height,dash::grid(self.window_width).0));

            panel = panel.push(
                crate::typography::label(resize_status)
                    .size(crate::typography::px(13))
                    .style(crate::appearance::paint(MUTED)),
            );

            body = body.push(card(panel));
        }

        scenery_view::FLAT.with(|f|f.set(cfg["glass"]==true));
        let timers = cycles::countdowns(settings, chrono::Utc::now());

        let mut tasks = column![row![
            widget_heading("Daily checklist"),
            horizontal_space(),
            self.dashboard_link(2, "View all")
        ]
        .align_y(Alignment::Center)]
        .spacing(14);
        let visible = self
            .records(2)
            .into_iter()
            .filter(|v| tasks::matches_character(v, &self.tasks.who))
            .collect::<Vec<_>>();
        for v in visible.iter().copied().take(6) {
            if self.store.native {
                tasks = tasks.push(self.dashboard_task(v, false));
                continue;
            }
            tasks = tasks.push(
                row![
                    crate::typography::label(if v["completed"] == true {
                        "Done"
                    } else {
                        "•"
                    })
                    .style(crate::appearance::paint(SAGE)),
                    crate::typography::label(s(v, "title")).width(Fill),
                    crate::typography::label(s(v, "category"))
                        .size(crate::typography::px(13))
                        .style(crate::appearance::paint(MUTED))
                ]
                .spacing(10),
            )
        }
        if visible.is_empty() {
            tasks = tasks.push(crate::typography::label("Open Dailies to add a task or change the character filter.").style(appearance::paint(MUTED)))
        }
        let mut roster = column![widget_title(self.scheme(), 6, "Roster")].spacing(14);
        for i in [5, 6, 7, 8, 15] {
            if self.section_hidden(i) { continue; }
            roster = roster.push(
                row![
                    self.dashboard_link(i, PAGES[i].0),
                    horizontal_space(),
                    crate::typography::label(self.records(i).len().to_string()).style(crate::appearance::paint(GOLD))
                ]
                .align_y(Alignment::Center),
            )
        }

        let n = self.planner.tasks.iter().filter(|e| !e.done).count();

        let mut widgets: Vec<(&str, El<'_>)> = Vec::new();

        for (key, index) in [("daily_reset", 0), ("weekly_reset", 1)] {
            if free || dash::visible(settings, key) {
                let seconds = timers.as_ref().map(|times| times[index]).unwrap_or(-1);
                widgets.push((key, reset_gauge::widget(
                    self.scheme(), index == 1, seconds, settings["autoReset"] != false, free || aligned && !self.dashboard_customizing,
                )));
            }
        }

        for (key, page) in [
            ("daily_summary", 2),
            ("weekly_summary", 3),
            ("goal_summary", 4),
        ] {
            if !free && !dash::visible(settings, key) {
                continue;
            }
            let all = self
                .records(page)
                .into_iter()
                .filter(|t| tasks::matches_character(t, &self.tasks.who))
                .collect::<Vec<_>>();

            let done = all.iter().filter(|t| tasks::completed(d, t)).count();

            let percent = if all.is_empty() {
                0.0
            } else {
                100.0 * done as f32 / all.len() as f32
            };

            widgets.push((
                key,
                card(
                    column![
                        widget_title(self.scheme(), page, PAGES[page].0),
                        crate::typography::label(format!("{done} / {}", all.len())).size(crate::typography::px(28)),
                        crate::typography::label(if !all.is_empty() && done == all.len() { "✓ All complete".to_owned() } else { format!("{percent:.0}% completed") })
                            .size(crate::typography::px(14))
                            .style(crate::appearance::paint(MUTED)),
                        meter(percent, SAGE),
                        self.dashboard_link(page, "View all")
                    ]
                    .spacing(8),
                ),
            ));
        }

        if self.store.native {
            widgets.push((
                "pinned_daily",
                self.dashboard_pinned("daily", "Pinned Dailies", 2),
            ));
            widgets.push((
                "pinned_companion", self.dashboard_pinned("companion", "Pinned Companion Dailies", 14),
            ));
            widgets.push((
                "pinned_weekly",
                self.dashboard_pinned("weekly", "Pinned Weeklies", 3),
            ));
            widgets.push((
                "pinned_goals",
                self.dashboard_pinned("goal", "Pinned goals", 4),
            ));
        }

        if self.store.native {
            if free || dash::visible(settings, "character") {
                widgets.push(("character", self.character_overview()))
            }
            if free || dash::visible(settings, "research") {
                if let Some(active) = self.research_widget() {
                    widgets.push(("research", active));
                }
            }
            if free || dash::visible(settings, "economy") {
                widgets.push(("economy", self.gold_widget()));
            }
            if free || dash::visible(settings, "gold_goal") {
                widgets.push(("gold_goal", self.goal_widget()));
            }
        }
        if free || self.store.native && dash::visible(settings,"companion_daily") {
            widgets.push(("companion_daily",self.routine_panel(true)));
        }
        widgets.push(("checklist", card(tasks)));
        widgets.push(("roster", card(roster)));

        widgets.push((
            "personal",
            card(
                column![
                    widget_title(self.scheme(), 1, "My Checklist"),
                    crate::typography::label(format!("{n} open tasks  ·  {} overdue", self.overdue_count()))
                        .size(crate::typography::px(15))
                        .style(crate::appearance::paint(MUTED)),
                    self.dashboard_link(1, "Open checklist")
                ]
                .spacing(10),
            ),
        ));

        if self.store.native && (free || dash::visible(settings,"adventure")){
            widgets.push(("adventure",self.latest_adventure()));
        }
        if self.store.native{widgets.push(("session",self.session_card()))}
        scenery_view::FLAT.with(|f|f.set(false));
        if cfg["hideEmpty"]==true && !self.dashboard_customizing{
            widgets.retain(|(k,_)|self.populated(k));
        }
        if free{return body.push(self.free_board(widgets,&pic)).into()}
        widgets=widgets.into_iter().map(|(k,v)|(k,scenery_view::glass(self,k,&pic,v))).collect();

        if aligned && !self.dashboard_customizing && self.store.native {
            // Move only visible widgets into the overview. Leave the rest in their saved grid.
            for keys in [
                &["daily_reset","weekly_reset","economy"][..],
                &["pinned_daily","pinned_companion"][..],
                &["pinned_weekly","pinned_goals"][..],
                &["research"][..],
            ] {
                let mut line = iced::widget::Row::new().spacing(16).width(Fill);
                let mut filled = false;
                for &key in keys {
                    if !dash::visible(settings,key) {continue;}
                    if let Some(index) = widgets.iter().position(|entry| entry.0 == key) {
                        let (_, widget) = widgets.remove(index);
                        if self.window_width < 1180. || crate::typography::px(16)>18. {
                            body=body.push(widget);
                        } else {
                            line=line.push(container(widget).width(Fill));
                            filled=true;
                        }
                    }
                }
                if filled {body=body.push(line);}
            }
        }
        let (columns, unit) = dash::grid(self.window_width);

        let mut packed: Vec<(u64, El<'_>)> = Vec::new();

        for key in order {
            if !dash::visible(settings, &key) {
                continue;
            }

            let Some(index) = widgets.iter().position(|w| w.0 == key.as_str()) else {
                continue;
            };

            let (_, widget) = widgets.remove(index);

            let requested = self
                .dashboard_resize
                .as_ref()
                .filter(|r| r.key == key)
                .map(|r| r.preview)
                .unwrap_or_else(|| dash::size(settings, &key));
            let span = if requested == 4 {
                columns
            } else {
                requested.min(columns)
            };

            let widget: El<'_> = if self.store.native && self.dashboard_customizing {
                let dragging = self.dashboard_dragging.as_ref() == Some(&key);

                let target = self.dashboard_drop_target.as_ref() == Some(&key);

                let name = dash::WIDGETS
                    .iter()
                    .find(|w| w.0 == key.as_str())
                    .map(|w| w.1)
                    .unwrap_or("Widget");

                let handle_text = if dragging {
                    format!("⠿  Moving {name}")
                } else if target {
                    "⠿  Release to move here".to_owned()
                } else {
                    format!("⠿  {name}")
                };

                let handle = iced::widget::mouse_area(
                    container(crate::typography::label(handle_text).size(crate::typography::px(14)).style(crate::appearance::paint(
                        if dragging || target { GOLD } else { SAGE },
                    )))
                    .padding([9, 12])
                    .width(Fill)
                    .style(move |theme| {
                        surface(
                            theme,
                            if dragging || target {
                                iced::color!(0x39482c)
                            } else {
                                PANEL
                            },
                            if dragging || target { SAGE } else { EDGE },
                        )
                    }),
                )
                .on_press(Msg::DashboardDragStart(key.clone()))
                .on_enter(Msg::DashboardDragHover(key.clone()))
                .on_exit(Msg::DashboardDragLeave(key.clone()))
                .on_release(Msg::DashboardDragDrop(key.clone()))
                .interaction(if dragging {
                    iced::mouse::Interaction::Grabbing
                } else {
                    iced::mouse::Interaction::Grab
                });

                let resizing = self
                    .dashboard_resize
                    .as_ref()
                    .map(|r| r.key == key)
                    .unwrap_or(false);

                let resize_text = if resizing {dash::size_name(requested)} else {"Resize"};

                let resize_handle = iced::widget::mouse_area(
                    container(
                        crate::typography::label(resize_text)
                            .size(crate::typography::px(14))
                            .style(crate::appearance::paint(if resizing { GOLD } else { SAGE })),
                    )
                    .padding([9, 12])
                    .style(move |theme| {
                        surface(
                            theme,
                            if resizing {
                                iced::color!(0x39482c)
                            } else {
                                PANEL
                            },
                            if resizing { GOLD } else { EDGE },
                        )
                    }),
                )
                .on_press(Msg::DashboardResizeStart(key.clone()))
                .interaction(iced::mouse::Interaction::ResizingHorizontally);

                let controls: El<'_> = if self.dashboard_resize.is_some() {
                    row![
                        container(crate::typography::label(name).size(crate::typography::px(14)).style(crate::appearance::paint(SAGE)))
                            .padding([9, 12])
                            .width(Fill),
                        resize_handle
                    ]
                    .spacing(4)
                    .into()
                } else {
                    row![handle, resize_handle].spacing(4).into()
                };

                column![controls, widget].spacing(4).into()
            } else {
                widget
            };

            packed.push((span, widget));
        }

        if !packed.is_empty() {
            body = body.push(crate::dashboard_layout::Masonry::new(columns, unit, packed));
        }

        body.push(
            crate::typography::label(&self.reference.warning)
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED)),
        )
        .into()
    }

    fn catalog(&self) -> El<'_> {
        let mut body = column![text_input("Search summaries…", &self.query)
            .on_input(Msg::Search)
            .padding(12)]
        .spacing(12);
        let query = self.query.to_lowercase();
        let mut count = 0;
        for v in self.records(self.page) {
            let (a, b) = describe(v);
            if !query.is_empty() && !format!("{a} {b}").to_lowercase().contains(&query) {
                continue;
            }
            count += 1;
            if count > self.limit {
                body = body
                    .push(crate::keys::button(crate::typography::button_text("Show more")).on_press(Msg::More));
                break;
            }
            let mut info =
                column![crate::typography::label(a).size(crate::typography::px(18)).style(crate::appearance::paint(SAGE))].spacing(5);
            if !b.is_empty() {
                info = info.push(crate::typography::label(b).size(crate::typography::px(15)).style(crate::appearance::paint(MUTED)))
            }
            body = body.push(card(info))
        }
        if count == 0 {
            body = body.push(if query.is_empty() {
                "No records in this section."
            } else {
                "No matching records."
            })
        }
        body.into()
    }
    fn checklist(&self) -> El<'_> {
        if self.path.is_none() {
            return crate::typography::label("Check the local planner file before restarting.").into();
        }
        if let Some((i,draft))=&self.checklist_title {
            return self.personal_editor(*i,draft);
        }
        let mut list = Column::new().spacing(16).push(
            row![
                crate::typography::label(format!("{} of {} complete",self.planner.tasks.iter().filter(|t|t.done).count(),self.planner.tasks.len())).style(appearance::paint(SAGE)),
                horizontal_space(),manage_tasks(self.managing_tasks),
                crate::keys::button(crate::typography::button_text("+ New task")).padding([9,14])
                    .on_press(Msg::RenameTask(self.planner.tasks.len()))
            ].align_y(Alignment::Center).spacing(12),
        );
        let overdue=self.overdue_count();
        if overdue>0 {
            list=list.push(crate::typography::label(format!("Overdue reminders  ·  {overdue}")).style(crate::appearance::paint(GOLD)));
        }
        for (i, t) in self.planner.tasks.iter().enumerate() {
            let mut line = row![crate::keys::checkbox(t.title.as_str(), t.done).text_size(18)
                .on_toggle(move |b| Msg::Check(i, b))
                .width(Fill)]
            .align_y(Alignment::Center)
            .spacing(10);
            line = if self.remove == Some(i) {
                line.push(
                    crate::keys::button(crate::typography::button_text("Cancel")).on_press(Msg::Remove(None)),
                )
                .push(
                    crate::keys::button(crate::typography::button_text("Delete · 30 days to restore"))
                        .style(button::danger)
                        .on_press(Msg::Delete),
                )
            } else {
                if self.managing_tasks {line.push(
                    crate::keys::button(crate::typography::button_text("Remove"))
                        .style(button::text)
                        .on_press(Msg::Remove(Some(i))),
                )} else {line.push(card_action("Edit",Msg::RenameTask(i)))}
            };
            list = list.push(card(self.personal_details(i, t, line.into())))
        }
        list.push(crate::typography::label("These tasks stay here until you remove them. Daily and weekly resets do not apply.").size(crate::typography::px(14)).style(crate::appearance::paint(MUTED))).into()
    }
    fn characters(&self) -> El<'_> {
        if let Some(r) = &self.removal {
            return card(
                column![
                    crate::typography::label(format!("Delete {}?", r.name))
                        .size(crate::typography::px(24))
                        .style(crate::appearance::paint(GOLD)),
                    crate::typography::label("The following records will be removed from the native workspace."),
                    crate::typography::label(&r.summary).style(crate::appearance::paint(INK)),
                    crate::typography::label("Restore these records together from Settings → Recently Deleted for 30 days.")
                        .style(crate::appearance::paint(MUTED)),
                    row![
                        crate::keys::button(crate::typography::button_text("Cancel"))
                            .on_press(Msg::CancelRemoval),
                        crate::keys::button(crate::typography::button_text("Delete character"))
                            .style(button::danger)
                            .on_press(Msg::ConfirmRemoval)
                    ]
                    .spacing(12)
                ]
                .spacing(16),
            );
        }
        if let Some(f) = &self.form {
            let input = |i: usize, p: &'static str| {
                text_input(p, &f.values[i])
                    .on_input(move |v| Msg::Field(i, v))
                    .padding(10)
            };
            let choice = |i: usize, options: &[&str]| {
                let mut list: Vec<String> = options.iter().map(|s| s.to_string()).collect();
                if !f.values[i].is_empty() && !list.contains(&f.values[i]) {
                    list.push(f.values[i].clone())
                }
                let sel = if f.values[i].is_empty() {
                    "Unassigned".to_string()
                } else {
                    f.values[i].clone()
                };
                crate::keys::picker(list, Some(sel), move |s| {
                    Msg::Field(i, if s == "Unassigned" { String::new() } else { s })
                })
                .width(Fill)
                .padding(10)
            };
            return card(
                column![
                    crate::typography::label(if f.id.is_some() {
                        "Edit character"
                    } else {
                        "New character"
                    })
                    .size(crate::typography::px(22))
                    .style(crate::appearance::paint(SAGE)),
                    row![
                        column![label("Character name *"), input(0, "Name")]
                            .spacing(6)
                            .width(Fill),
                        column![label("Class"), input(1, "Class")]
                            .spacing(6)
                            .width(Fill)
                    ]
                    .spacing(16),
                    row![
                        column![label("Server"), choice(2, &["NA", "EU"])]
                            .spacing(6)
                            .width(Fill),
                        column![
                            label("Role"),
                            choice(
                                3,
                                &[
                                    "Unassigned",
                                    "Tank",
                                    "Healer",
                                    "DPS",
                                    "Support DPS",
                                    "Support Healer",
                                    "Hybrid"
                                ]
                            )
                        ]
                        .spacing(6)
                        .width(Fill)
                    ]
                    .spacing(16),
                    column![
                        label("Notes"),
                        input(4, "Mount training, skyshards, reminders…")
                    ]
                    .spacing(6),
                    row![
                        horizontal_space(),
                        crate::keys::button(crate::typography::button_text("Cancel"))
                            .style(button::secondary)
                            .on_press(Msg::Cancel),
                        crate::keys::button(crate::typography::button_text("Save character"))
                            .on_press(Msg::SaveCharacter)
                    ]
                    .spacing(12)
                ]
                .spacing(20),
            );
        }
        let mut body = column![row![
            text_input("Search characters…", &self.query)
                .padding(10)
                .on_input(Msg::Search),
            crate::keys::button(crate::typography::button_text("Add character"))
                .padding(10)
                .on_press(Msg::Edit(None))
        ]
        .spacing(14)]
        .spacing(14);
        let mut count = 0;
        for c in self.reference.rows("characters") {
            let (name, desc) = describe(c);
            if !format!("{name} {desc}")
                .to_lowercase()
                .contains(&self.query.to_lowercase())
            {
                continue;
            }
            count += 1;
            let builds = self
                .reference
                .rows("playerBuilds")
                .iter()
                .filter(|b| b["characterId"] == c["id"])
                .collect::<Vec<_>>();
            let active = builds
                .iter()
                .find(|b| b["id"].is_string() && b["id"] == c["activeBuildId"])
                .map(|b| s(b, "name"))
                .unwrap_or("None");
            let mut details = column![
                crate::typography::label(name).size(crate::typography::px(22)).style(crate::appearance::paint(SAGE)),
                crate::typography::label(desc).style(crate::appearance::paint(MUTED)),
                crate::typography::label(format!(
                    "Saved builds  {}     •     Active build  {active}",
                    builds.len()
                ))
                .style(crate::appearance::paint(GOLD))
                .size(crate::typography::px(15))
            ]
            .spacing(7)
            .width(Fill);
            if !s(c, "notes").is_empty() {
                details = details.push(crate::typography::label(s(c, "notes")))
            }
            body = body.push(card(
                row![
                    details,
                    crate::keys::button(crate::typography::button_text("Edit"))
                        .on_press(Msg::Edit(Some(s(c, "id").into()))),
                    crate::keys::button(crate::typography::button_text("Delete"))
                        .style(button::danger)
                        .on_press(Msg::RemoveCharacter(s(c, "id").into()))
                ]
                .spacing(12),
            ))
        }
        if count == 0 {
            body = body.push("No matching characters.")
        }
        body.into()
    }
    fn workspace_controls(&self) -> El<'_> {
        if !self.store.native {
            return Column::new().into();
        }
        let count = dashboard::WIDGETS
            .iter()
            .filter(|w| dashboard::visible(&self.reference.data["settings"], w.0))
            .count();
        card(
            column![
                crate::typography::label("Workspace").size(crate::typography::px(22)).style(appearance::paint(SAGE)),
                row![
                    crate::typography::label(format!(
                        "{} characters    •    {} player builds",
                        self.reference.rows("characters").len(),
                        self.reference.rows("playerBuilds").len()
                    )),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("Manage characters"))
                        .on_press(Msg::Page(5))
                ]
                .align_y(Alignment::Center),
                row![
                    crate::typography::label(format!(
                        "{count} of {} widgets enabled",
                        dashboard::WIDGETS.len()
                    )),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("Customize Dashboard"))
                        .on_press(Msg::ArrangeWidgets)
                ]
                .align_y(Alignment::Center),
                row![
                    crate::typography::label("Revisit preferences or add characters.")
                        .size(crate::typography::px(14))
                        .style(appearance::paint(MUTED)),
                    horizontal_space(),
                    crate::keys::button(crate::typography::button_text("Run setup again"))
                        .style(button::secondary)
                        .on_press(Msg::Setup(setup::Action::Open))
                ]
                .align_y(Alignment::Center)
            ]
            .spacing(12),
        )
    }
    fn deleted_records(&self)->El<'static>{
        use crate::{companions::val,recovery::{self as bin,Action::*},typography::label as txt};
        let mut body=column![widget_heading("Recently Deleted"),
            txt("Restore a record within 30 days without undoing later edits. Deleted records stay local and may remain in backups."),
            txt("Characters and builds include linked deletions. Restore a note or test before restoring a separately removed attachment.").size(15).color(MUTED)
        ].spacing(14);
        let mut entries=Vec::new();
        for item in self.reference.rows(bin::BIN){
            let row=&item["row"];
            let title=["title","name","description","item","category","kind"].iter()
                .map(|k|val(row,k)).find(|s|!s.is_empty()).unwrap_or("Untitled");
            let mut title=title.chars().take(100).collect::<String>();
            let linked=crate::companions::rows(item,"related").len();
            if linked>0{title.push_str(&format!("  ·  {linked} linked records"));}
            if item["kind"]=="transactions"{
                title.push_str(&format!("  ·  {}g  ·  {}",row["amount"],val(row,"date")));
            }
            entries.push((val(item,"deleted"),bin::name(val(item,"kind")),title));
        }
        for (key,_,entry) in &self.planner.deleted{
            entries.push((key.as_str(),"My Checklist",entry.title.clone()));
        }
        entries.retain(|(t,_,_)|bin::valid(t));
        entries.sort_by(|a,b|b.0.cmp(a.0));
        if entries.is_empty(){body=body.push(txt("Nothing to restore."))}
        for (key,kind,title) in entries{
            let Ok(time)=chrono::DateTime::parse_from_rfc3339(key) else{continue};
            let zone=economy::timezone(&self.reference.data);
            let date=time.with_timezone(&zone);
            let Some(until)=time.checked_add_signed(chrono::Duration::days(30)) else{continue};
            let mut line=column![txt(format!("{}   ·   {}   ·   Expires {}",kind,date.format("%b %d, %Y %H:%M"),until.with_timezone(&zone).format("%b %d, %Y %H:%M"))).size(15).color(GOLD),
                txt(title).size(19)].spacing(9);
            if let Some((_,purge))=self.recover.as_ref().filter(|(t,_)|t==key){
                line=line.push(txt(if *purge{"Delete permanently from this workspace? Existing backups are unaffected."}
                    else if kind=="Transaction"{"Restore this transaction and recalculate balances and goals?"}else{"Restore this record?"}))
                    .push(row![card_action("Cancel",Msg::Recover(Cancel)),crate::keys::button(txt(if *purge{"Delete permanently"}else{"Confirm restore"}))
                        .style(if *purge{button::danger}else{button::primary}).on_press(Msg::Recover(Confirm))].spacing(16));
            }else{
                line=line.push(row![card_action("Restore",Msg::Recover(Select(key.to_owned(),false))),
                    crate::keys::button(txt("Delete permanently")).style(button::text).on_press(Msg::Recover(Select(key.to_owned(),true)))].spacing(14))
            }
            body=body.push(card(line))
        }
        body.into()
    }
    fn settings(&self) -> El<'_> {
        if self.backups.prompt.is_some()
            || self.backups.pending.is_some()
            || self.backups.busy
            || self.backups.reviewing_history
        {
            return self.backups_panel();
        }
        if let Some(d) = &self.prefs {
            return self.preferences(d);
        }
        let mut panel = column![
            label(if self.store.native {
                "NATIVE WORKSPACE"
            } else {
                "READ-ONLY PREVIEW"
            }),
            crate::typography::label(&self.reference.origin),
            crate::typography::label(format!(
                "Time zone    •    {}",
                setup::zone(&self.reference.data["settings"])
            ))
            .style(crate::appearance::paint(SAGE))
        ]
        .spacing(14);
        if !self.store.blocked && !self.store.native {
            panel = panel.push(
                crate::keys::button(crate::typography::button_text(if self.store.native {
                    "Run setup again"
                } else {
                    "Open setup"
                }))
                .style(button::secondary)
                .on_press(Msg::Setup(setup::Action::Open)),
            )
        }
        if self.store.native || self.store.blocked {
            panel = panel.push(label("RECOVERY")).push(
                crate::typography::label(self.store.backup().display().to_string())
                    .size(crate::typography::px(14))
                    .style(crate::appearance::paint(MUTED)),
            );
            if self.store.backup().is_file() {
                panel=panel.push(if self.confirm_restore{
column![crate::typography::label("Replace the native workspace with the previous saved version? Your separate checklist stays unchanged."),row![crate::keys::button(crate::typography::button_text("Cancel")).on_press(Msg::Restore(false)),crate::keys::button(crate::typography::button_text("Restore previous")).style(button::danger).on_press(Msg::ConfirmRestore)].spacing(12)].spacing(10)
}else{column![crate::keys::button(crate::typography::button_text("Restore previous copy")).style(button::secondary).on_press(Msg::Restore(true))]})
            } else {
                panel=panel.push(crate::typography::label("No previous copy available. A backup is created before each workspace change.").style(crate::appearance::paint(MUTED)))
            }
        }
        if let Some(group @ 4..=9)=self.finder.group{
            let panel=match group{
                4=>self.privacy_controls(),5=>self.workspace_controls(),6=>self.backups_panel(),
                7=>self.reset_controls(),9=>self.deleted_records(),_=>self.maintenance_controls()
            };
            return column![row![crate::keys::button(crate::typography::button_text("All settings")).on_press(Msg::Page(13)),
                crate::keys::button(crate::typography::button_text("Search settings")).on_press(Msg::Find(find::Action::Settings))].spacing(10),panel].spacing(18).into()
        }
        column![
            text_input("Search settings…","").on_input(|q|Msg::Find(find::Action::Query(q))).on_submit(Msg::Find(find::Action::Settings)).padding(10),
            self.preference_summary(),
            card_action("Recently Deleted",Msg::OpenRecovery),
            card_action("Dashboard Appearance",Msg::Scene(scenery::Action::Settings)),
            self.privacy_controls(),
            self.workspace_controls(),
            self.backups_panel(),
            self.reset_controls(),
            card(panel),
            card(
                column![
                    label("ABOUT"),
                    crate::typography::label(format!(
                        concat!(
                            "ESO Command Center    •    Native ",
                            env!("CARGO_PKG_VERSION"),
                            "    •    {}"
                        ),
                        if cfg!(windows) { "Windows" } else if cfg!(target_os="macos") {"macOS"} else { "Linux" }
                    )),
                    crate::typography::label("Local saves    •    No ads, analytics or online services")
                        .style(appearance::paint(MUTED)),
                    iced::widget::horizontal_rule(1),
                    label("CREDITS"),
                    crate::typography::label("Ganja Haze  ·  @ganjahaze420").style(appearance::paint(SAGE)),
                    crate::typography::label("Project creator and lead. Designed the features and tested the app on Linux and Windows.")
                        .size(crate::typography::px(15)).style(appearance::paint(MUTED)),
                    crate::typography::label("ChatGPT and Codex by OpenAI").style(appearance::paint(SAGE)),
                    crate::typography::label("Generated the original Rust application code and automated tests under Ganja Haze’s direction.")
                        .size(crate::typography::px(15)).style(appearance::paint(MUTED)),
                    iced::widget::horizontal_rule(1),
                    label("MY CHECKLIST"),
                    crate::typography::label(
                        data::location()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default()
                    )
                ]
                .spacing(10)
            ),
            self.maintenance_controls()
        ]
        .spacing(16)
        .into()
    }
}
impl App {
    fn setup_view<'a>(&'a self, w: &'a setup::Setup) -> El<'a> {
        use setup::{Action::*, DAYS, ZONES};
        let native = self.store.native;
        let opt = |i: usize, mut choices: Vec<String>| {
            if !choices.contains(&w.options[i]) {
                choices.push(w.options[i].clone())
            }
            crate::keys::picker(choices, Some(w.options[i].clone()), move |s| {
                Msg::Setup(Set(i, s))
            })
            .width(Fill)
            .padding(9)
        };
        let server = || vec!["NA".to_string(), "EU".into()];
        let hours = || (0..24).map(|n| format!("{n:02}:00")).collect::<Vec<_>>();
        let names = ["Welcome", "Preferences", "Characters", "Review"];
        let mut steps = row![].spacing(10);
        for (i, t) in names.iter().enumerate() {
            steps = steps.push(
                container(crate::typography::label(format!("{}   {t}", i + 1)).size(crate::typography::px(15)).style(
                    crate::appearance::paint(if w.step == i { GOLD } else { MUTED }),
                ))
                .width(Fill)
                .padding(10)
                .style(move |theme| surface(theme, PANEL, if i == w.step { GOLD } else { EDGE })),
            )
        }
        let mut layout = column![
            row![
                image(self.logo.clone()).width(58).height(58),
                column![
                    label("ESO COMMAND CENTER"),
                    heading(if native {
                        "Workspace setup"
                    } else {
                        "Welcome to Tamriel"
                    })
                ]
                .spacing(3)
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            steps
        ]
        .spacing(20);
        if !self.store.notice.is_empty() {
            layout = layout.push(crate::typography::label(&self.store.notice).style(crate::appearance::paint(GOLD)))
        }
        let mut body = column![].spacing(16);
        match w.step {
            0 => {
                if native {
                    body=body.push(crate::typography::label("Update your preferences").size(crate::typography::px(22)).style(crate::appearance::paint(SAGE))).push("Your existing characters and records stay in place. You can add more characters during setup. Changes are saved together when you finish.")
                } else {
                    body = body.push(
                        row![
                            crate::keys::button(crate::typography::button_text("Import backup"))
                                .on_press(Msg::Backup(backup::Action::Import)),
                            crate::typography::label("Protected backup, ZIP or workspace JSON")
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    );
                    if !self.backups.status.is_empty() {
                        body = body.push(crate::typography::label(&self.backups.status).style(appearance::paint(GOLD)))
                    }
                    body = body.push(iced::widget::horizontal_rule(1));
                    body=body.push(crate::typography::label("Start a new workspace").size(crate::typography::px(22)).style(crate::appearance::paint(SAGE))).push("Begin with the eight companions and an empty task list. Your existing files stay untouched. Skip setup to browse sample data.")
                }
            }
            1 => {
                let selected = setup::Zone(&w.options[1]);
                let mut zones = ZONES.map(|(id, _)| setup::Zone(id)).to_vec();
                if !zones.contains(&selected) {
                    zones.push(selected)
                }
                let zone_picker = crate::keys::picker(zones, Some(selected), |zone| {
                    Msg::Setup(Set(1, zone.0.to_owned()))
                })
                .width(Fill)
                .padding(9);
                body = body
                    .push(
                        row![
                            column![label("Server"), opt(0, server())]
                                .spacing(6)
                                .width(Fill),
                            column![label("Time zone"), zone_picker]
                                .spacing(6)
                                .width(iced::Length::FillPortion(2))
                        ]
                        .spacing(12),
                    )
                    .push(
                        row![
                            column![label("Daily reset"), opt(2, hours())]
                                .spacing(6)
                                .width(Fill),
                            column![label("Weekly day"), opt(3, DAYS.map(String::from).to_vec())]
                                .spacing(6)
                                .width(Fill),
                            column![label("Weekly reset"), opt(4, hours())]
                                .spacing(6)
                                .width(Fill)
                        ]
                        .spacing(12),
                    );
                for (i, t) in [
                    "Automatic resets",
                    "Completion sounds",
                    "Achievement sounds",
                    "Achievement confetti",
                ]
                .into_iter()
                .enumerate()
                {
                    body = body
                        .push(crate::keys::checkbox(t, w.flags[i]).on_toggle(move |v| Msg::Setup(Toggle(i, v))))
                }
                body=body.push(crate::typography::label("Resets use local time in the selected zone. Achievement sounds and confetti play on completion when enabled.").size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)))
            }
            2 => {
                body = body
                    .push(
                        crate::typography::label("Add a character")
                            .size(crate::typography::px(22))
                            .style(crate::appearance::paint(SAGE)),
                    )
                    .push("Optional. You can manage characters later in Settings.");
                if native {
                    body = body.push(
                        crate::typography::label(format!(
                            "Existing characters kept   {}",
                            self.reference.rows("characters").len()
                        ))
                        .style(crate::appearance::paint(MUTED)),
                    )
                }
                body = body
                    .push(
                        row![
                            text_input("Character name", &w.options[5])
                                .on_input(|s| Msg::Setup(Set(5, s)))
                                .padding(10),
                            text_input("Class", &w.options[6])
                                .on_input(|s| Msg::Setup(Set(6, s)))
                                .padding(10),
                            container(opt(7, server())).width(100)
                        ]
                        .spacing(10),
                    )
                    .push(
                        crate::keys::button(crate::typography::button_text("Add to list"))
                            .on_press(Msg::Setup(Add)),
                    );
                for (i, f) in w.additions.iter().enumerate() {
                    body = body.push(
                        row![
                            crate::typography::label(format!("{}   ·   {}", f.values[0], f.values[2])),
                            horizontal_space(),
                            crate::keys::button(crate::typography::button_text("Remove"))
                                .style(button::text)
                                .on_press(Msg::Setup(Remove(i)))
                        ]
                        .align_y(Alignment::Center),
                    )
                }
            }
            _ => {
                body = body
                    .push(
                        crate::typography::label(if native {
                            "Update this workspace"
                        } else {
                            "Create a new workspace"
                        })
                        .size(crate::typography::px(22))
                        .style(crate::appearance::paint(SAGE)),
                    )
                    .push(crate::typography::label(format!(
                        "{}    •    {}",
                        w.options[0],
                        setup::Zone(&w.options[1])
                    )))
                    .push(crate::typography::label(format!(
                        "Daily at {}    •    Weekly on {} at {}",
                        w.options[2], w.options[3], w.options[4]
                    )))
                    .push(
                        crate::typography::label(format!("New characters   {}", w.additions.len()))
                            .style(crate::appearance::paint(GOLD)),
                    );
                for f in &w.additions {
                    body = body.push(crate::typography::label(format!(
                        "{}   {}   {}",
                        f.values[0], f.values[1], f.values[2]
                    )))
                }
            }
        }
        let mut actions = row![
            crate::keys::button(crate::typography::button_text(if native {
                "Cancel"
            } else {
                "Skip setup"
            }))
            .style(button::text)
            .on_press(Msg::Setup(Close)),
            horizontal_space()
        ]
        .spacing(12);
        if w.step > 0 {
            actions = actions.push(
                crate::keys::button(crate::typography::button_text("Back"))
                    .style(button::secondary)
                    .on_press(Msg::Setup(Back)),
            )
        }
        actions = actions.push(
            crate::keys::button(crate::typography::button_text(if w.step == 3 {
                "Finish setup"
            } else if w.step == 0 && !native {
                "Start fresh"
            } else {
                "Continue"
            }))
            .padding([9, 16])
            .on_press(Msg::Setup(if w.step == 3 { Finish } else { Next })),
        );
        layout = layout.push(card(body)).push(actions);
        scrollable(
            container(container(layout).max_width(780).width(Fill))
                .padding(30)
                .center_x(Fill),
        )
        .height(Fill)
        .width(Fill)
        .id(scrollable::Id::new("main"))
        .into()
    }
}
