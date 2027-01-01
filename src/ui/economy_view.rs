mod history;
use super::*;
mod distribution;
use crate::companions::rows;
use crate::economy::{Action::*, *};
use iced::widget::{column, progress_bar};
use super::navigation::Ledger;

use Msg::Economy as E;
const GREEN: Color = iced::color!(0x9ad19a);
const RED: Color = iced::color!(0xf09d96);
const BLUE: Color = iced::color!(0x91bfed);
const PURPLE: Color = iced::color!(0xc6a4ed);
fn tint(n: i128) -> Color {
    if n < 0 {
        RED
    } else {
        GREEN
    }
}
fn btn(name: &'static str, action: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(name).size(crate::typography::px(15)))
        .padding([9, 14])
        .on_press(E(action))
        .into()
}
fn chart_mode(income: bool) -> El<'static> {
    let segment = |name: &'static str, selected: bool| -> El<'static> {
        let caption = crate::typography::button_text(name);
        if selected {
            container(caption.style(appearance::paint(SAGE)))
                .padding([7, 14])
                .style(|theme| {
                    let palette = appearance::palette(theme);
                    surface(theme, palette.active, palette.accent)
                }).into()
        } else {
            crate::keys::button(caption).padding([7, 14]).style(button::text)
                .on_press(E(ToggleDirection)).into()
        }
    };
    row![segment("Spending", !income), segment("Income", income)]
        .spacing(3).align_y(Alignment::Center).into()
}

fn reset_button(name: &'static str, action: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(name).size(crate::typography::px(15)))
        .padding([9, 14])
        .style(|theme, status| {
            let mut style = button::danger(theme, status);
            let fill = match status {
                button::Status::Hovered => iced::color!(0xc33241),
                button::Status::Pressed => iced::color!(0x921e2d),
                _ => iced::color!(0xb32435),
            };
            style.background = Some(fill.into());
            style.text_color = Color::WHITE;
            style.border = Border {
                width: 1.,
                color: if crate::appearance::palette(theme).light() {
                    iced::color!(0x921e2d)
                } else {
                    iced::color!(0xf47f88)
                },
                radius: 5.into(),
            };
            style
        })
        .on_press(E(action))
        .into()
}
fn link(name: &'static str, action: Action) -> El<'static> {
    crate::keys::button(crate::typography::button_text(name).size(crate::typography::px(15)))
        .style(button::text)
        .on_press(E(action))
        .into()
}
fn transaction_button(name:&'static str,mode:&'static str,tint:Color,small:bool)->El<'static>{
        let caption=crate::typography::button_text(name);
        let control=crate::keys::button(if small{caption.size(crate::typography::px(15))}else{caption})
            .padding(if small{[7,6]}else{[9,14]})
            .on_press(E(Start(mode))).style(move|theme,status| {
                let color=appearance::palette(theme).foreground(tint);
                let hot=matches!(status,button::Status::Hovered|button::Status::Pressed);
                button::Style {
                    background:Some(Color{a:if hot {0.20}else{0.07},..color}.into()),
                    border:Border{width:1.,color,radius:8.into()},
                    text_color:color,..Default::default()
                }
            });
        if small{control.width(Fill).into()}else{control.into()}
}
pub(super) fn compact_actions(initialized:bool)->El<'static>{
    let action=|name,mode,color|transaction_button(name,mode,color,true);
    let mut panel=column![
        row![action("+ Income","income",GREEN),action("− Expense","expense",RED)].spacing(8),
        row![action("Transfer","transfer",BLUE),action("Reconcile","reconcile",PURPLE)].spacing(8)
    ].spacing(8);
    if !initialized{panel=panel.push(btn("Set starting balances",Start("opening")))}
    panel.push(card_action("Open ledger",Msg::Pocket(crate::pocket::Action::Ledger))).into()
}
pub(super) fn pocket_balances(b:Balance)->El<'static>{
    let line=|name:&'static str,value:Option<i128>,color|row![
        crate::typography::label(name).width(Fill),
        crate::typography::label(display(value)).style(appearance::paint(if value.is_some_and(|v|v<0){RED}else{color}))
    ].spacing(6);
    column![line("Carried",b.carried,INK),line("Bank",Some(b.bank),INK),line("Total gold",b.total(),GOLD)].spacing(5).into()
}
fn ledger_actions(initialized: bool) -> El<'static> {
    let action=|name,mode,color|transaction_button(name,mode,color,false);
    let setup=if initialized {reset_button("Reset economy tracker",Start("reset"))}
        else {btn("Set starting balances",Start("opening"))};
    row![action("+ Income","income",GREEN),action("− Expense","expense",RED),
        action("Reconcile","reconcile",PURPLE),action("Bank transfer","transfer",BLUE),setup]
        .spacing(12).align_y(Alignment::Center).wrap().into()
}
fn title(x: impl Into<String>) -> iced::widget::Text<'static> {
    crate::typography::label(x.into()).font(crate::typography::HEADING).size(crate::typography::px(20)).style(crate::appearance::paint(INK))
}
fn amount(compact: bool, scheme: &appearance::Scheme, icon: Ledger, name: &'static str, n: Option<i128>, c: Color) -> El<'static> {
    let tint = if n.is_some_and(|x| x < 0) { RED } else { c };
    let figure = match (icon, n) {
        (Ledger::Income | Ledger::Net, Some(v)) if v > 0 => format!("+{}", gold(v)),
        (Ledger::Expense, Some(v)) if v > 0 => format!("-{}", gold(v)),
        _ => display(n),
    };
    let color = match icon {
        Ledger::Income | Ledger::Expense => scheme.foreground(tint),
        _ => scheme.gold,
    };
    let gap = if compact { 8 } else { 16 };
    let side:u16 = if compact { 32 } else { 48 };
    let base = if compact { 22 } else { 32 };
    let size = match figure.chars().count() {
        0..=10 => base,
        11..=13 => base - 4,
        _ => 16,
    };
    let label = crate::typography::label(name).size(crate::typography::px(16));
    let number = crate::typography::label(figure).size(crate::typography::px(size))
        .font(crate::typography::HEADING).style(appearance::paint(tint));
    let symbol = image(navigation::ledger(icon,color)).width(side).height(side);
    card(row![symbol,column![label,number].width(Fill).spacing(4)]
        .spacing(gap).align_y(Alignment::Center))
}

fn trio([a,b,c]: [El<'static>; 3], narrow: bool) -> El<'static> {
    if narrow { column![a,b,c].spacing(8).into() }
    else { row![a,b,c].spacing(12).into() }
}

fn totals(scheme: &appearance::Scheme, b: Balance, narrow: bool, compact: bool) -> El<'static> {
    trio([
        amount(compact, scheme, Ledger::Coins, "Carried", b.carried, INK),
        amount(compact, scheme, Ledger::Bank, "Bank", Some(b.bank), INK),
        amount(compact, scheme, Ledger::Purse, "Total gold", b.total(), GOLD)
    ], narrow)
}
fn field(k: &'static str, l: &'static str, s: &str) -> El<'static> {
    column![
        label(l),
        text_input("", s)
            .padding(10)
            .on_input(move |x| E(Field(k, x)))
    ]
    .width(Fill)
    .spacing(6)
    .into()
}
fn menu(k: &'static str, l: &'static str, opts: Vec<String>, x: &str) -> El<'static> {
    column![
        label(l),
        crate::keys::picker(opts, Some(x.to_owned()), move |x| E(Field(k, x)))
            .padding(10)
            .width(Fill)
    ]
    .spacing(6)
    .width(Fill)
    .into()
}
fn options(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}
fn categories(d: &Value) -> Vec<String> {
    let mut opts = options(&CATEGORIES);
    for t in crate::companions::rows(d, "transactions") {
        let c = category(t);
        if !matches!(c, "Writs & Quests" | "Crafting & Refining") && !opts.iter().any(|x| x == c) {
            opts.push(c.into())
        }
    }
    opts
}
fn description(t: &Value) -> String {
    [s(t, "description"), s(t, "item")]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("  ·  ")
}
fn tx_line(t: &Value, date: String, i: Option<usize>) -> El<'static> {
    let n = crate::tasks::num(&t["amount"]) as i128;
    let (sign, c) = match s(t, "kind") {
        "transfer" => ("", BLUE),
        "expense" => ("-", RED),
        _ => ("+", GREEN),
    };
    let mut x = column![row![
        container(crate::typography::label(kind(t)).font(crate::typography::BUTTON)
            .size(crate::typography::px(14)).style(appearance::paint(c)))
            .padding([4, 9]).style(move |theme| {
                let color = appearance::palette(theme).foreground(c);
                container::Style {
                    background: Some(Color { a: 0.10, ..color }.into()),
                    border: Border { radius: 6.into(), width: 1., color: Color { a: 0.5, ..color } },
                    ..Default::default()
                }
            }),
        crate::typography::label(category(t).to_owned()).size(crate::typography::px(16)).width(Fill),
        crate::typography::label(format!("{sign}{}", gold(n)))
            .size(crate::typography::px(19))
            .style(crate::appearance::paint(c))
    ]
    .spacing(12)
    .align_y(Alignment::Center)]
    .spacing(7);
    let desc = description(t);
    if !desc.is_empty() {
        x = x.push(crate::typography::label(desc).style(crate::appearance::paint(INK)).size(crate::typography::px(15)))
    }
    let info = format!(
        "{}    ·    {}{}",
        date,
        route(t),
        if t["reconciliation"] == true {
            "    ·    Reconciled"
        } else {
            ""
        }
    );
    let mut bar = row![
        crate::typography::label(info).size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)),
        horizontal_space()
    ]
    .align_y(Alignment::Center);
    if let Some(i) = i {
        bar = bar.push(link("Edit", Edit(i))).push(
            crate::keys::button(
                crate::typography::button_text("Delete")
                    .size(crate::typography::px(15))
                    .style(crate::appearance::paint(RED)),
            )
            .style(button::text)
            .on_press(E(Delete(i))),
        )
    }
    let record=card(x.push(bar.wrap()));
    if i.is_some(){find::context(record,11,s(t,"id"),false)}else{record}
}
impl App {
    pub(super) fn gold_widget(&self) -> El<'_> {
        let d=&self.reference.data;
        let b=balances(d);
        let mut lines=column![
            widget_title(self.scheme(),11,"Total gold"),
            crate::typography::label(display(b.total())).size(crate::typography::px(32))
                .font(crate::typography::HEADING).style(appearance::paint(SAGE)),
            crate::typography::label(format!("Bank   {}",gold(b.bank))),
            crate::typography::label(format!("Net profit   {}",gold(b.net()))).style(appearance::paint(tint(b.net())))
        ].spacing(8);
        if let Some(t)=featured_goal(d,&self.tasks.who){
            let pct=tasks::percent(d,t);
            lines=lines.push(crate::typography::label(format!("{}   ·   {pct:.0}%",s(t,"title"))))
                .push(meter(pct,GOLD));
        }
        card(lines.push(self.dashboard_link(11,"Open ledger")))
    }
    pub(super) fn goal_widget(&self) -> El<'_> {
        let d=&self.reference.data;
        let mut v=column![widget_title(self.scheme(),11,"Gold goal")].spacing(9);
        if let Some(t)=featured_goal(d,&self.tasks.who){
            v=v.push(self.gold_progress(t,balances(d),None));
        }else{
            v=v.push(crate::typography::label("No active goal for this character. Create one in Economy."));
        }
        card(v.push(self.dashboard_link(11,"View gold goals")))
    }
    fn gold_progress(&self,t:&Value,b:Balance,pace:Option<(&crate::store::Result<i128>,chrono::NaiveDate)>)->El<'static>{
        use crate::typography::label as text;
        let current=tasks::gold_amount(b,t).map(i128::from);
        let target=i128::from(tasks::total(t));
        let pct=if t["completed"]==true {100.0} else {(100.0*current.unwrap_or(0) as f32/target as f32).clamp(0.0,100.0)};
        let metric=match tasks::metric(t){"bank"=>"Bank gold","netProfit"=>"Net profit",_=>"Total gold"};
        let mut detail=column![
            row![text(s(t,"title").to_owned()).font(crate::typography::BUTTON).width(Fill),
                text(format!("{pct:.0}%")).style(appearance::paint(SAGE))].spacing(10),
            meter(pct,GOLD),
            text(format!("{metric}   ·   {} / {}",display(current),gold(target))),
        ].spacing(7);
        if let Some((rate,today))=pace{
            let info=match current{
                _ if t["completed"]==true=>"Marked complete".into(),
                None=>"Set starting balances to track this goal.".into(),
                Some(n) if n>=target=>"Target reached".into(),
                Some(n)=>{
                    let left=target-n;
                    let date=projection(rate,left,today);
                    format!("{} remaining   ·   {date}",gold(left))
                }
            };
            detail=detail.push(text(info).size(crate::typography::px(14)).style(appearance::paint(MUTED)));
            if tasks::metric(t)=="bank" && current.is_some_and(|n|n<target) && rate.is_ok() {
                detail=detail.push(text("Assumes all new savings are deposited.").size(crate::typography::px(14)))
            }
            if !s(t,"characterName").is_empty(){detail=detail.push(text(s(t,"characterName").to_owned()))}
            if !s(t,"subtitle").is_empty(){detail=detail.push(text(s(t,"subtitle").to_owned()))}
        }
        detail.into()
    }
    fn gold_panel(&self)->El<'static>{
        use tasks::Action::{Edit,GoldManage,GoldCollapse,GoldTab,GoldArchive,GoldFeature};
        use Msg::Tracker as T;
        use crate::typography::label as text;
        let d=&self.reference.data;
        let managing=self.tasks.managing_gold;
        let archived=self.tasks.archived_gold;
        let goals=rows(d,"items").iter().filter(|t|tasks::economy(t));
        let archived_count=goals.clone().filter(|t|t["archived"]==true).count();
        let active_count=goals.clone().count()-archived_count;
        let collapsed=d["settings"]["goldGoalsCollapsed"]==true && !managing;
        let featured=featured_goal(d,&self.tasks.who);
        let mut header=row![title("Gold goals"),horizontal_space(),
            card_action(if managing {"Done"}else{"Manage goals"},T(GoldManage(!managing))),
            card_action(if collapsed {"Show"}else{"Minimize"},T(GoldCollapse))
        ].spacing(10).align_y(Alignment::Center);
        if managing && !archived {header=header.push(card_action("+ New goal",T(Edit(None))))}
        let mut body=column![header.wrap()].spacing(12);
        if collapsed{return card(body)}
        let today=chrono::Utc::now().with_timezone(&timezone(d)).date_naive();
        let b=balances(d);
        let rate=savings_rate(d,today);
        if !managing {
            if let Some(t)=featured {body=body.push(self.gold_progress(t,b,Some((&rate,today))))}
            else if active_count==0 && archived_count>0 {
                body=body.push(text(format!("No active goals. Find {archived_count} archived under Manage goals.")));
            }
            else {body=body.push(row![text("Choose a savings target for this character.").width(Fill),
                card_action("+ New goal",T(Edit(None)))].spacing(10).align_y(Alignment::Center))}
        }else{
            let tab=|name:String,show_archived:bool| -> El<'static> {
                let caption=text(name).font(crate::typography::BUTTON);
                if archived==show_archived {
                    container(caption.style(appearance::paint(SAGE))).padding([7,14])
                        .style(|theme| {
                            let palette=appearance::palette(theme);
                            surface(theme,palette.active,palette.accent)
                        }).into()
                } else {
                    crate::keys::button(caption).padding([7,14]).style(button::text)
                        .on_press(T(GoldTab(show_archived))).into()
                }
            };
            body=body.push(row![tab(format!("Active  ·  {active_count}"),false),
                tab(format!("Archived  ·  {archived_count}"),true)].spacing(8).align_y(Alignment::Center));
            let hint=match (archived,active_count,archived_count) {
                (true,_,0)=>"No archived goals. Use Archive on an active goal to move it here.",
                (true,_,_)=>"Hidden from the Dashboard. Progress follows your current ledger. Restore a goal to make it active again.",
                (false,0,0)=>"Create a gold goal to start tracking your savings.",
                (false,0,_)=>"No active goals. Restore a goal from Archived or create a new one.",
                _=>"All characters   ·   Goals share the live ledger. Projections assume all net savings go toward each target."
            };
            body=body.push(text(hint).style(appearance::paint(MUTED)));
            for t in goals.filter(|t|(t["archived"]==true)==archived) {
                let id=s(t,"id").to_owned();
                let mut actions=row![card_action(if archived {"Restore"} else {"Archive"},
                    T(GoldArchive(id.clone(),!archived)))].spacing(10).align_y(Alignment::Center);
                if !archived {
                    actions=actions.push(card_action("Edit",T(Edit(Some(id.clone())))));
                    if featured.is_some_and(|f|f["id"]==t["id"]){actions=actions.push(text("Featured").style(appearance::paint(GOLD)))}
                    else {actions=actions.push(card_action("Feature on Dashboard",T(GoldFeature(id.clone()))))}
                }
                actions=actions.push(crate::keys::button(crate::typography::button_text("Delete goal"))
                    .style(button::danger).padding([7,12]).on_press(T(tasks::Action::Ask(id))));
                body=body.push(iced::widget::horizontal_rule(1)).push(self.gold_progress(t,b,Some((&rate,today)))).push(actions.wrap());
            }
        }
        card(body)
    }
    pub(super) fn economy_view(&self) -> El<'_> {
        let pocket=self.pocket.full.is_some();
        if !pocket && (self.tasks.draft.is_some() || self.tasks.leave.is_some()){return self.tracker_view()}
        if let Some(id) = self.tasks.deleting.as_ref().filter(|_|!pocket) {
            if let Some(t) = rows(&self.reference.data,"items").iter().find(|t|tasks::economy(t) && t["id"] == id.as_str()) {
                return card(column![
                    title("Delete gold goal?"),
                    self.gold_progress(t,balances(&self.reference.data),None),
                    crate::typography::label("Restore this goal and its notes from Settings → Recently Deleted for 30 days. Gold balances and transactions stay unchanged."),
                    row![card_action("Cancel",Msg::Tracker(tasks::Action::Cancel)),
                        crate::keys::button(crate::typography::button_text("Delete goal"))
                            .style(button::danger).padding([8,14]).on_press(Msg::Tracker(tasks::Action::Delete(id.clone())))
                    ].spacing(16).align_y(Alignment::Center)
                ].spacing(16));
            }
        }
        let st = &self.economy;
        let scale = crate::typography::px(16) / 16.;
        let cell = (self.window_width - SIDEBAR - 64. - 24.) / 3.;
        let narrow = cell < 82. + 138. * scale;
        let compact = !narrow && cell < 104. + 196. * scale;
        let scheme = self.scheme();
        let d = &self.reference.data;
        let tz = timezone(d);
        let b = balances(d);
        let mut body = Column::new().spacing(14);
        if !st.error.is_empty() {
            body = body.push(crate::typography::label(&st.error).style(crate::appearance::paint(RED)))
        }
        if st.leave.is_some() {
            return body
                .push(card(
                    column![
                        title("Discard unsaved changes?"),
                        crate::typography::label("Leaving this screen will discard the open entry."),
                        row![
                            btn("Keep editing", Back),
                            crate::keys::button(crate::typography::button_text("Discard"))
                                .style(button::danger)
                                .on_press(E(Discard))
                        ]
                        .spacing(10)
                    ]
                    .spacing(16),
                ))
                .into();
        }
        if let Some(f) = &st.form {
            let x = &f.fields;
            let name = match f.mode.as_str() {
                "opening" => "Starting balances",
                "reconcile" => "Update carried gold",
                "transfer" => "Bank transfer",
                "expense" => "Expense",
                "reset" => "Reset economy tracker?",
                "delete" => "Delete transaction?",
                _ => "Income",
            };
            let heading = if f.mode == "delete" {
                name.into()
            } else if f.review {
                format!("Review   /   {name}")
            } else if f.index.is_some() {
                format!("Edit   /   {name}")
            } else {
                name.into()
            };
            body = body
                .push(
                    row![title(heading), horizontal_space(), btn("Cancel", Cancel)]
                        .align_y(Alignment::Center),
                )
                .push(label("CURRENT BALANCES"))
                .push(if pocket{pocket_balances(b)}else{totals(scheme, b, narrow, compact)});
            if f.review {
                if f.mode == "reset" {
                    body=body.push(card(crate::typography::label(format!("This clears all {} transactions (including hidden entries), all transactions in Recently Deleted, starting balances and trade history. Long-term goals stay saved and their progress recalculates. Cancel to keep everything.",rows(d,"transactions").len())).style(crate::appearance::paint(RED))));
                } else if f.mode == "reconcile" {
                    body = body.push(card(crate::typography::label(f.breakdown(d).unwrap_or_default())));
                } else if f.mode == "delete" {
                    body=body.push(tx_line(&f.original,local(s(&f.original,"date"),tz),None)).push(crate::typography::label("Balances and goals will recalculate. Restore from Settings → Recently Deleted for 30 days.").style(crate::appearance::paint(RED)))
                } else if f.mode == "opening" {
                    body=body.push(card(crate::typography::label(format!("Starting amounts    ·    Carried {}g    ·    Bank {}g\nAll transactions will be applied to these starting amounts.",s(x,"carried"),s(x,"bank")))))
                } else {
                    let mut t = x.clone();
                    t["kind"] = f.mode.clone().into();
                    t["amount"] = s(x, "amount").replace(',', "").trim().to_string().into();
                    body = body.push(tx_line(&t, s(x, "date").to_owned(), None))
                }
                match f.projected(d) {
                    Ok(next) => {
                        body = body
                            .push(label("BALANCES AFTER THIS CHANGE"))
                            .push(if pocket{pocket_balances(next)}else{totals(scheme, next, narrow, compact)});
                        if next.bank < 0 || next.carried.is_some_and(|n| n < 0) {
                            body=body.push(crate::typography::label("This leaves a negative balance. Check your starting amounts and any missing transactions.").style(crate::appearance::paint(RED)))
                        }
                    }
                    Err(err) => {
                        return body
                            .push(crate::typography::label(err).style(crate::appearance::paint(RED)))
                            .into()
                    }
                }
                let actions = if matches!(f.mode.as_str(), "delete" | "reset") {
                    row![
                        btn("Cancel", Cancel),
                        horizontal_space(),
                        if f.mode == "reset" {
                            reset_button("Reset entire economy", Confirm)
                        } else {
                            crate::keys::button(crate::typography::button_text("Confirm deletion"))
                            .style(button::danger)
                            .on_press(E(Confirm))
                            .into()
                        }
                    ]
                } else {
                    row![
                        btn(if pocket{"Edit"}else{"Back to edit"}, Back),
                        horizontal_space(),
                        btn(if pocket{"Save entry"}else{"Confirm and save"}, Confirm)
                    ]
                };
                return body.push(actions).into();
            }
            let input = |k, l| field(k, l, s(x, k));
            let mut form = Column::new().spacing(if pocket{9}else{16});
            let pair=|a:El<'static>,b:El<'static>|->El<'static>{
                if pocket{column![a,b].spacing(9).into()}else{row![a,b].spacing(14).into()}
            };
            let mut submit = "Review";
            match f.mode.as_str(){
 "opening"=>{form=form.push(crate::typography::label("Enter the amounts you held before the first transaction. Changing these amounts keeps your transaction history.").style(crate::appearance::paint(MUTED))).push(pair(input("carried","Starting carried gold"),input("bank","Starting bank gold")))}
 "reconcile"=>{form=form.push(crate::typography::label("How much gold are you carrying right now? Leave out bank gold.").style(crate::appearance::paint(MUTED))).push(input("amount","Gold in your bag now")).push(input("repair","Repair cost (optional)")).push(crate::typography::label("Already paid for repairs? Enter the cost only if you haven’t logged it yet. We won’t subtract it twice.").size(crate::typography::px(14)));
 if f.repairs().unwrap_or_default()>0 {if let Ok(line)=f.breakdown(d){form=form.push(crate::typography::label(line));}} else if let Ok(diff)=f.difference(d){let msg=if diff<0{submit="Enter expense";format!("You spent {}. Choose a category next.",gold(-diff))}else if diff>0{submit="Review income";format!("You gained {}.",gold(diff))}else{submit="Done";"Your balance matches.".into()};form=form.push(crate::typography::label(msg).style(crate::appearance::paint(tint(diff))))}}
 _=>{
 if x["reconciliation"]==true{form=form.push(crate::typography::label("Carried gold reconciliation").style(crate::appearance::paint(PURPLE)))}else{
 form=form.push(menu("kind","Transaction type",options(&KINDS[1..]),if f.mode=="transfer"{"Transfer"}else{name}))}
 let transfer=f.mode=="transfer";let k=if transfer{"fromAccount"}else{"account"};
 let direction=if transfer{["Carried to Bank","Bank to Carried"]}else{["Carried","Bank"]};
 let choice=crate::keys::picker(direction,Some(direction[(x[k]=="bank")as usize]),move|a|E(Field(k,if a==direction[0]{"carried"}else{"bank"}.into()))).width(Fill).padding(10);
 form=form.push(pair(input("amount","Gold amount"),column![label(if transfer{"Direction"}else{"Account"}),choice].width(Fill).spacing(6).into()));
 if !pocket || !transfer{form=form.push(pair(menu("category","Category",categories(d),category(x)),input("date","Date & time   ·   YYYY-MM-DD HH:MM")))}
 else{form=form.push(input("date","Date & time   ·   YYYY-MM-DD HH:MM"))}
 form=form
 .push(input("description","Description  ·  optional"))
 .push(crate::typography::label(format!("Times use {}.",crate::setup::zone(&d["settings"]))).size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)))
 }}
            return body
                .push(if pocket{form.into()}else{card(form)})
                .push(row![
                    btn("Cancel", Cancel),
                    horizontal_space(),
                    btn(submit, Review)
                ])
                .into();
        }
        if st.history {return history::view(d,st)}
        body = body.push(ledger_actions(opening(d).0.is_some())).push(totals(scheme, b, narrow, compact));
        let result=st.report(d, chrono::Utc::now().with_timezone(&tz).date_naive());
        if let Ok(report)=&result {
            let r=report.sums;
            body=body.push(trio([
                amount(compact, scheme, Ledger::Income, "Income", Some(r.income), GREEN),
                amount(compact, scheme, Ledger::Expense, "Expenses", Some(r.expense), RED),
                amount(compact, scheme, Ledger::Net, "Net profit", Some(r.net()), tint(r.net()))
            ], narrow)).push(crate::typography::label(format!("{} · totals follow transaction filters",st.selection("period")))
                .size(crate::typography::px(14)).style(crate::appearance::paint(MUTED)));
        }
        if b.carried.is_none() {
            body=body.push(crate::typography::label("Set your starting gold to see your carried and total balances. All existing transactions will be included.").style(crate::appearance::paint(GOLD)))
        }
        
        body=body.push(row![title("Gold over time"),horizontal_space(),card_action("Economy history",E(History(true)))].align_y(Alignment::Center)).push(self.gold_panel());
        let mut cats = categories(d);
        cats.insert(0, "All categories".into());
        let mut filters = column![
            row![
                title("Transaction history"),
                horizontal_space(),
                link("Reset filters", Reset)
            ]
            .align_y(Alignment::Center),
            row![
                menu(
                    "period",
                    "Period",
                    options(&PERIODS),
                    st.selection("period")
                ),
                menu("kind", "Type", options(&KINDS), st.selection("kind")),
                menu("category", "Category", cats, st.selection("category"))
            ]
            .spacing(12)
        ]
        .spacing(12);
        if st.selection("period") == "Custom dates" {
            filters = filters.push(
                row![
                    field("start", "From  ·  YYYY-MM-DD", st.selection("start")),
                    field("end", "Through  ·  YYYY-MM-DD", st.selection("end"))
                ]
                .spacing(12),
            )
        }
        filters = filters.push(
            text_input(
                "Search description, item, account or amount…",
                st.selection("search"),
            )
            .padding(9)
            .on_input(|x| E(Field("search", x))),
        );
        let filters = card(filters);
        let report = match result {
            Ok(r) => r,
            Err(e) => {
                return body.push(filters)
                    .push(crate::typography::label(e).style(crate::appearance::paint(GOLD)))
                    .into()
            }
        };
        let income=st.chart_income;
        let mut chart=column![row![
            widget_heading(if income {"Income by category"}else{"Spending by category"}),
            horizontal_space(),
            link(if st.chart_hidden {"Show"}else{"Minimize"},ToggleChart)
        ].align_y(Alignment::Center)].spacing(9);
        if !st.chart_hidden {
            let (total,entries)=by_category(&report,income);
            let mut controls = row![chart_mode(income)].spacing(12).align_y(Alignment::Center);
            if total > 0 {
                controls = controls.push(link(if st.ring_hidden { "Show chart" } else { "Bars only" }, ToggleRing));
            }
            chart = chart.push(controls.wrap());
            chart=chart.push(crate::typography::label(if total==0 {
                "No matching transactions. Check the type and category filters.".to_string()
            }else{
                if income {
                    format!("{} in this view · includes reconciled income", gold(total))
                } else {
                    format!("{} spent in this view · excludes balance adjustments", gold(total))
                }
            }));
            if total > 0 {
                chart = chart.push(distribution::view(
                    self.scheme(), total, entries, !st.ring_hidden, income,
                    self.window_width >= 1180. && crate::typography::px(16) <= 18.,
                ));
            }
        }
        body = body.push(card(chart)).push(filters);
        let r = report.sums;
        let limit = st.limit.max(50);
        body = body
            .push(
                crate::typography::label(format!(
                    "Transactions   {}     /     Transfers   {}     /     {}",
                    report.list.len(),
                    r.transfers,
                    crate::setup::zone(&d["settings"])
                ))
                .size(crate::typography::px(14))
                .style(crate::appearance::paint(MUTED)),
            );
        if report.list.is_empty() {
            body = body.push(card(
                if rows(d, "transactions").is_empty() {
                    column![widget_heading("Start your ledger"),
                        crate::typography::label("Record gold earned or spent to see your category breakdown."),
                        row![btn("Add income", Start("income")), btn("Add expense", Start("expense"))].spacing(8).wrap()
                    ].spacing(10)
                } else {
                    column![widget_heading("No matching transactions"), link("Reset filters", Reset)].spacing(8)
                },
            ))
        }
        if !report.list.is_empty() && self.window_width>=1250. && crate::typography::px(16)<=18. {
            let mut table=column![row![
                label("DATE & TIME").width(160),label("TYPE").width(106),
                label("CATEGORY").width(170),label("DESCRIPTION").width(Fill),
                label("AMOUNT").width(130),label("ACTIONS").width(148)
            ].spacing(10)].spacing(11);
            for (i,t,stamp) in report.list.iter().take(limit) {
                let n=crate::tasks::num(&t["amount"]) as i128;
                let (sign,color)=match s(t,"kind") {"transfer"=>("",BLUE),"expense"=>("-",RED),_=>("+",GREEN)};
                let account=format!("{}{}",route(t),if t["reconciliation"]==true {" · Reconciled"} else {""});
                let line=row![
                    crate::typography::label(stamp.clone()).size(crate::typography::px(14)).width(160),
                    crate::typography::label(kind(t)).style(appearance::paint(color)).width(106),
                    crate::typography::label(category(t).to_owned()).width(170),
                    column![crate::typography::label(description(t)),
                        crate::typography::label(account).size(crate::typography::px(13)).style(appearance::paint(MUTED))]
                        .width(Fill),
                    crate::typography::label(format!("{sign}{}",gold(n))).font(crate::typography::HEADING)
                        .size(crate::typography::px(19)).style(appearance::paint(color)).width(130),
                    row![link("Edit",Edit(*i)),link("Delete",Delete(*i))].width(148)
                ].align_y(Alignment::Center).spacing(10);
                table=table.push(iced::widget::horizontal_rule(1)).push(find::context(line,11,s(t,"id"),false));
            }
            body=body.push(card(table));
        } else {
            for (i,t,stamp) in report.list.iter().take(limit) {
                body=body.push(tx_line(t,stamp.clone(),Some(*i)));
            }
        }
        
        if report.list.len() > limit {
            body = body.push(btn("Show more", More))
        }
        body.into()
    }
}
