use super::{btn,cap,j,link,sub,Choice};
use crate::ui::{card,companion_view,meter,El,Fill,Alignment,SAGE,GOLD,MUTED,horizontal_space};
use crate::journal::{Action::{Analytics,Open}, insights::*,val};
use crate::typography::label;
use iced::widget::{column,row};
use serde_json::Value;

fn picker(names: Vec<String>, selected: usize, filters: &Filters,
          change: impl Fn(&mut Filters,usize)+'static) -> El<'static> {
    let choices:Vec<_> = names.into_iter().enumerate().map(|(i,name)| Choice(i.to_string(),name)).collect();
    let current = choices.get(selected).cloned();
    let old = filters.clone();
    crate::keys::picker(choices,current,move |choice| {
        let mut next = old.clone();
        change(&mut next,choice.0.parse().unwrap_or_default());
        j(Analytics(Some(next)))
    }).padding(9).width(Fill).into()
}

fn muted(s: impl Into<String>) -> iced::widget::Text<'static> {
    label(s.into()).style(crate::appearance::paint(MUTED)).size(crate::typography::px(14))
}

fn panel(review: &Review<'_>, filters: &Filters, idx: usize, left: bool, scale: f64) -> El<'static> {
    let group = &review.groups[idx];
    let metric = &METRICS[filters.metric];
    let color = if left { SAGE } else { GOLD };
    let points = group.points(review.tests,metric);
    let mut header = row![].align_y(Alignment::Center).spacing(12);
    if let Some(c) = group.companion {
        header = header.push(companion_view::face(c,None,56.));
    }
    let selector = picker(review.groups.iter().map(Group::label).collect(),idx,filters,move |f,i| {
        if left {
            if f.right == Some(i) { f.right = Some(f.left); }
            f.left = i;
        } else {
            if f.left == i { f.left = f.right.unwrap_or_default(); }
            f.right = Some(i);
        }
    });
    header = header.push(column![sub(group.name.clone()),muted(format!("{} of {} attempts measured",points.len(),group.reports.len()))].spacing(3).width(Fill));
    let mut body = column![header, selector].spacing(12);
    if let (Some(avg),Some((i,n))) = (average(&points),best(&points,metric)) {
        body = body.push(row![
            column![cap("AVERAGE"),sub(metric.display(avg)).style(crate::appearance::paint(color))].width(Fill),
            column![cap("PERSONAL BEST"),sub(metric.display(n))].width(Fill)
        ].spacing(10))
        .push(row![muted(val(&review.tests[i]["date"])),horizontal_space(),link("Best report",Open(true,i))].align_y(Alignment::Center));
    } else {
        body = body.push(muted("No measurements for this metric. Try another metric or build."));
    }
    body = body.push(cap("ATTEMPTS   ·   NEWEST FIRST"));
    for (i,n) in points.into_iter().rev() {
        let date = val(&review.tests[i]["date"]);
        body = body.push(column![
            row![muted(if date.is_empty() {"Undated".into()} else {date}),horizontal_space(),
                label(metric.display(n)),link("Report",Open(true,i))].spacing(8).align_y(Alignment::Center),
            meter((n / scale * 100.) as f32,color)
        ].spacing(3));
    }
    card(body)
}

pub(super) fn view(data: &Value, filters: &Filters, wide: bool) -> El<'static> {
    let mut body = column![row![sub("Companion analytics"),horizontal_space(),btn("All tests",Analytics(None))]
        .align_y(Alignment::Center)].spacing(16);
    let review = review(data,filters.encounter);
    let groups = &review.groups;
    if groups.is_empty() {
        return body.push(card(column![sub("No companion reports yet"),
            muted("Save a companion test with an encounter and measurements to see performance here.")].spacing(10))).into()
    }
    let mut f = filters.clone();
    f.metric = f.metric.min(METRICS.len()-1);
    f.left = f.left.min(groups.len()-1);
    f.right = f.right.filter(|&i| i < groups.len() && i != f.left)
        .or_else(|| groups.iter().position(|g| g.name != groups[f.left].name))
        .or_else(|| (0..groups.len()).find(|&i| i != f.left));
    let metric = &METRICS[f.metric];
    let encounters = picker(review.encounters.clone(),f.encounter,&f,|f,i|{
        f.encounter = i;
        f.left = 0;
        f.right = None;
    });
    let metrics = picker(METRICS.iter().map(|m|m.1.into()).collect(),f.metric,&f,|f,i| f.metric=i);
    body = body.push(row![
        column![cap("ENCOUNTER"),encounters].spacing(6).width(Fill),
        column![cap("METRIC"),metrics].spacing(6).width(Fill)
    ].spacing(16));
    body = body.push(muted(format!("{} is better   ·   Shared scale   ·   Unmeasured attempts excluded",
        if metric.3 {"Lower"} else {"Higher"})));
    let mut scale = 1.0_f64;
    for idx in [Some(f.left),f.right].into_iter().flatten() {
        for (_,n) in groups[idx].points(review.tests,metric) { scale = scale.max(n); }
    }
    let left = panel(&review,&f,f.left,true,scale);
    if let Some(idx) = f.right {
        let right = panel(&review,&f,idx,false,scale);
        body = if wide {body.push(row![left,right].spacing(16))} else {body.push(left).push(right)};
    } else {
        body = body.push(left).push(muted("Test another companion or setup in this encounter to compare results."));
    }
    let ranks = rankings(&review,metric);
    if !ranks.is_empty() {
        let mut table = column![sub("Encounter rankings"),muted(format!("Average {} across all versions of each build. Check difficulty and assistance in the reports.",metric.1.to_lowercase()))].spacing(12);
        let mut rank = 0;
        let mut previous = None;
        for (index,(group,avg,count,i)) in ranks.into_iter().enumerate() {
            if previous != Some(avg) { rank = index+1; previous = Some(avg); }
            table = table.push(row![cap(format!("#{rank}")),label(group.label()).width(Fill),
                muted(format!("n = {count}")),label(metric.display(avg)),link("Best report",Open(true,i))]
                .spacing(14).align_y(Alignment::Center));
        }
        body = body.push(card(table));
    }
    body.into()
}
