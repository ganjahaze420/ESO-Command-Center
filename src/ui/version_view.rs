use super::*;
use crate::versions::{self,Action::*,Key,Revision};
use crate::typography::label as text;
use crate::companions::val;
use iced::widget::{column,horizontal_rule};
use Msg::Version as send;

pub(super) fn history_button(owner:&str,id:&str)->El<'static>{
    card_action("History",send(Open(Key::new(owner,id))))
}
fn gold(s:impl Into<String>)->iced::widget::Text<'static>{
    text(s.into()).size(crate::typography::px(15)).style(appearance::paint(GOLD))
}
fn label_for(i:usize,r:&Revision<'_>,n:usize)->String{
    let current=if i+1==n {" · Current"}else{""};
    format!("v{}{}   {}",i+1,current,r.date)
}
fn selector(list:&[Revision<'_>],i:usize,left:bool)->El<'static>{
    let options:Vec<_>=list.iter().enumerate().rev().map(|(j,r)|label_for(j,r,list.len())).collect();
    let selected=label_for(i,&list[i],list.len());
    let names=options.clone();
    let picker=crate::keys::picker(options,Some(selected),move |x|{
        let index=names.iter().position(|s|s==&x).unwrap_or(0);
        send(Pick(left,names.len()-1-index))
    }).width(Fill).padding(9);
    column![gold(if left{"Selected revision"}else{"Compare with"}),picker].spacing(6).width(Fill).into()
}
fn reports(r:&Revision<'_>,index:usize)->El<'static>{
    let mut col=column![gold(format!("v{}   ·   {}",index+1,val(r.build,"name")))].spacing(9).width(Fill);
    if r.reports.is_empty(){col=col.push("No matching test reports")}
    let mut reports=r.reports.clone();
    reports.sort_by_key(|(_,t)|(val(t,"target").to_lowercase(),val(t,"date").to_owned()));
    for (i,t) in reports {
        let mut numbers=vec![];
        for (k,l,u) in [("damageDuration","Time"," s"),("lowestHealth","Lowest","%"),("deaths","Deaths",""),("dps","DPS",""),("hps","HPS","")]{
            let x=journal::value(&t["measurements"][k]);
            if !x.is_empty(){
                if k=="damageDuration" {
                    if let Some(seconds)=journal::analysis::seconds(&x).filter(|s|s.fract()==0.) {
                        numbers.push(format!("Time  {}",crate::session::time(seconds as u64)));
                        continue;
                    }
                }
                numbers.push(format!("{l}  {x}{}",if x.contains(':'){""}else{u}))
            }
        }
        let target=if val(t,"target").is_empty(){journal::title(t)}else{val(t,"target").to_owned()};
        col=col.push(horizontal_rule(1)).push(text(target))
            .push(text(numbers.join("  ·  ")).style(appearance::paint(SAGE)))
            .push(row![text(val(t,"date").to_owned()).width(Fill),card_action("Report",send(Report(i)))].align_y(Alignment::Center));
    }
    card(col)
}
impl App {
    pub(super) fn version_view(&self)->El<'static>{
        let Some(st)=self.versions.as_ref() else{return text("No build selected").into()};
        let list=versions::timeline(&self.reference.data,&st.key);
        let mut body=column![row![widget_heading("Build history"),horizontal_space(),card_action("Back to builds",send(Close))]
            .align_y(Alignment::Center)].spacing(14);
        let (Some(a),Some(b))=(list.get(st.left),list.get(st.right)) else{return body.push("Build unavailable.").into()};
        if st.confirm {
            return body.push(card(column![
                widget_heading("Restore this setup?"),
                text(format!("Make v{} of {} current. All later revisions and reports will be kept. The current owner stays the same.",st.left+1,val(a.build,"name"))),
                row![card_action("Cancel",send(Confirm(false))),card_action("Restore revision",send(Restore))].spacing(16)
            ].spacing(12))).into()
        }
        if list.len()==1 {
            return body.push(card(column![
                gold(label_for(0,a,1)),
                text("This is the first saved version. Your next edit will preserve this setup for comparison."),
                card_action("Duplicate selected",send(Copy))
            ].spacing(12))).push(reports(a,0)).into()
        }
        let mut controls=row![card_action("Duplicate selected",send(Copy))].spacing(12);
        if st.left+1!=list.len(){controls=controls.push(card_action("Restore selected",send(Confirm(true))))}
        let fields=versions::fields(a.build,b.build);
        let count=fields.values().filter(|v|v[0]!=v[1]).count();
        let full=st.full || count==0;
        body=body.push(card(column![
            row![selector(&list,st.left,true),selector(&list,st.right,false)].spacing(14),
            controls.wrap()
        ].spacing(12)));
        let mut diff=column![row![widget_heading("Setup comparison"),horizontal_space(),
            gold(format!("{count} changed field{}",if count==1{""}else{"s"}))].align_y(Alignment::Center)].spacing(9);
        if count>0 {diff=diff.push(card_action(if full{"Changes only"}else{"Show all fields"},send(Full)))}
        for (name,values) in fields {
            let changed=values[0]!=values[1];
            if !changed && !full{continue}
            let cell=|i:usize|text(if values[i].is_empty(){"—".to_owned()}else{values[i].clone()}).width(Fill)
                .style(appearance::paint(if i==1 && changed {SAGE}else{INK}));
            diff=diff.push(horizontal_rule(1)).push(gold(name)).push(row![cell(0),cell(1)].spacing(14));
        }
        body=body.push(row![reports(a,st.left),reports(b,st.right)].spacing(14)).push(card(diff));
        let mut log=column![widget_heading("Revision timeline")].spacing(12);
        for (i,r) in list.iter().enumerate().rev(){
            let summary=if i==0{"First recorded setup".to_owned()}else{
                let names:Vec<_>=versions::fields(list[i-1].build,r.build).into_iter()
                    .filter(|(_,v)|v[0]!=v[1]).map(|(k,_)|k).collect();
                format!("{} change{} · {}",names.len(),if names.len()==1{""}else{"s"},names.into_iter().take(4).collect::<Vec<_>>().join(", "))
            };
            log=log.push(horizontal_rule(1)).push(row![
                column![gold(label_for(i,r,list.len())),text(summary)].spacing(4).width(Fill),
                text(if r.reports.is_empty(){"Untested".into()}else{format!("{} report{}",r.reports.len(),if r.reports.len()==1{""}else{"s"})}),
                card_action("Select",send(Pick(true,i)))
            ].spacing(12).align_y(Alignment::Center));
        }
        body.push(card(log)).into()
    }
}
