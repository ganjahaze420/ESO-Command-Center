use super::*;
use chrono::{Datelike,Months};
use crate::typography::label as text;
use iced::widget::column;

fn summary(name:&str,n:Option<i128>,color:Color)->El<'static>{
    column![text(name.to_owned()).style(appearance::paint(MUTED)),
        title(display(n)).style(appearance::paint(color))].spacing(4).width(Fill).into()
}
pub(super) fn view(d:&Value,st:&crate::economy::State)->El<'static>{
    let today=chrono::Utc::now().with_timezone(&timezone(d)).date_naive();
    let start=st.month.unwrap_or(today).with_day(1).unwrap_or(today);
    let m=ledger_month(d,start,today);
    let dates=m.months.clone();
    let names:Vec<_>=dates.iter().map(|x|x.format("%B %Y").to_string()).collect();
    let options=names.clone();
    let picker=crate::keys::picker(options,Some(start.format("%B %Y").to_string()),move|x|{
        let i=names.iter().position(|name|name==&x).unwrap_or_default();
        E(Month(dates[i]))
    }).padding(9).width(190);
    let mut nav=row![title("Economy history"),horizontal_space(),card_action("Back to ledger",E(History(false)))].align_y(Alignment::Center);
    nav=nav.spacing(10);
    let mut months=row![picker].spacing(10).align_y(Alignment::Center);
    if let Some(prev)=start.checked_sub_months(Months::new(1)){months=months.push(link("Previous",Month(prev)))}
    if let Some(next)=start.checked_add_months(Months::new(1)).filter(|n| *n<=today){
        months=months.push(link("Next",Month(next)))
    }
    months=months.push(link("This month",Month(today)));
    let mut body=column![nav,months.wrap()].spacing(14);
    let index=st.day.unwrap_or(usize::MAX).min(m.days.len()-1);
    let day=m.days[index];
    let mut chart=column![row![title("Daily closing balance"),horizontal_space(),
        text(format!("Opening   {}",display(m.opening))).style(appearance::paint(GOLD))].align_y(Alignment::Center)].spacing(12);
    let mut low=i128::MAX;
    let mut high=i128::MIN;
    for n in m.days.iter().filter_map(|d|d.total()){low=low.min(n);high=high.max(n)}
    if low<=high {
        let mut graph=iced::widget::Row::new().spacing(3).width(Fill).align_y(Alignment::End);
        for (i,point) in m.days.iter().enumerate(){
            let ratio=if high==low {0.5}else{(point.total().unwrap_or(low)-low) as f32/(high-low) as f32};
            let selected=i==index;
            let bar=container(iced::widget::Space::with_height(8.+100.*ratio)).width(Fill)
                .style(move |theme|container::Style{
                    background:Some(appearance::palette(theme).foreground(if selected{GOLD}else{SAGE}).into()),
                    border:Border{radius:3.into(),..Default::default()},..Default::default()
                });
            let hit=container(bar).height(112).width(Fill).align_y(Alignment::End);
            graph=graph.push(crate::keys::button(hit).style(button::text).padding(0).width(Fill).on_press(E(Day(i))));
        }
        chart=chart.push(text(format!("Range   {} – {}   ·   Select a bar to inspect that day",gold(low),gold(high))).style(appearance::paint(MUTED)))
            .push(graph).push(row![text("1"),horizontal_space(),text(m.days.len().to_string())]);
    }else {chart=chart.push("Set opening balances in the ledger to see your gold balance graph.")}
    let mut date=row![title(m.dates[index].format("%b %d").to_string()),horizontal_space(),
        title(display(day.total())).style(appearance::paint(GOLD))].spacing(12).align_y(Alignment::Center);
    if index>0{date=date.push(link("Earlier",Day(index-1)))}
    if index+1<m.days.len(){date=date.push(link("Later",Day(index+1)))}
    chart=chart.push(iced::widget::horizontal_rule(1)).push(date)
        .push(row![summary("Income",Some(day.income),GREEN),summary("Expenses",Some(day.expense),RED),
            summary("Net profit",Some(day.net()),tint(day.net()))].spacing(12))
        .push(text(format!("Carried   {}     ·     Bank   {}     ·     Transfers   {}",display(day.carried),gold(day.bank),day.transfers)));
    body=body.push(card(chart));
    let mut compare=column![title("Monthly spending"),text("Full ledger, independent of transaction filters. Includes balance corrections.").style(appearance::paint(MUTED))].spacing(9);
    let largest=m.totals.expense.max(m.prior.expense).max(1);
    for (name,amount,color) in [(if start.year()==today.year() && start.month()==today.month() {"Month to date"}else{"Selected month"},m.totals.expense,GOLD),("Previous full month",m.prior.expense,SAGE)]{
        compare=compare.push(row![text(name).width(175),meter(100.*amount as f32/largest as f32,color),text(gold(amount))].spacing(12).align_y(Alignment::Center));
    }
    compare=compare.push(text(format!("Income   {}     ·     Net profit   {}",gold(m.totals.income),gold(m.totals.net()))));
    let mut purchases=column![title("Largest purchases")].spacing(12);
    if m.purchases.is_empty(){purchases=purchases.push("No purchases recorded this month.")}
    for i in m.purchases {
        let tx=&d["transactions"][i];
        let description=s(tx,"description");
        purchases=purchases.push(row![
            text(local(s(tx,"date"),timezone(d)).chars().take(10).collect::<String>()).style(appearance::paint(MUTED)),
            text(if description.is_empty(){category(tx).to_string()}else{format!("{}   ·   {description}",category(tx))}).width(Fill),
            text(gold(crate::tasks::num(&tx["amount"]) as i128)).style(appearance::paint(RED)),
            link("Edit",Edit(i))
        ].spacing(12).align_y(Alignment::Center));
    }
    if m.undated>0 {body=body.push(text(format!("{} undated entries excluded from history.",m.undated)).style(appearance::paint(GOLD)))}
    body.push(card(compare)).push(card(purchases)).into()
}
