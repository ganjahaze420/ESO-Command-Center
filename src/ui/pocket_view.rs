use super::*;
use crate::{pocket::Action::*,session::{Action as Act,Control},typography::label as text};
use iced::widget::{column,progress_bar};
use Msg::{Pocket,Session};

impl App {
    pub(super) fn pocket_view(&self)->El<'_>{
        let st=&self.pocket;
        let d=&self.reference.data;
        let tools=row![
            card_action("Full view",Pocket(Full)),
            card_action(if st.folded{"Expand"}else{"Collapse"},Pocket(Fold)),
            crate::keys::checkbox("On top",st.pinned).on_toggle(|v|Pocket(Pin(v)))
        ].align_y(Alignment::Center).spacing(9);
        let mut body=Column::new().spacing(10);
        if !self.store.notice.is_empty(){body=body.push(text(self.store.notice.clone()).style(appearance::paint(GOLD)))}
        if !self.error.is_empty(){body=body.push(text(self.error.clone()).style(appearance::paint(GOLD)))}
        if let Some(mut p)=session::read(d).ok().and_then(|b|b.active){
            session::refresh(self,&mut p);
            let count=p.steps.iter().filter(|a|a.done).count();
            let current=p.steps.get(p.selected).filter(|a|!a.done && !a.skipped);
            if !st.folded{
                body=body.push(row![text(p.name.clone()).width(Fill).style(appearance::paint(GOLD)),text(format!("{count} / {}",p.steps.len()))].spacing(10))
                    .push(progress_bar(0.0..=p.steps.len().max(1) as f32,count as f32).height(7));
                if let Some(c)=crate::companions::rows(d,"companions").iter().find(|c|c["id"]==p.companion){
                    let builds=crate::companions::rows(c,"builds");
                    let build=builds.iter().find(|b|b["id"]==p.build).or_else(||builds.iter().find(|b|b["id"]==c["activeBuildId"]));
                    body=body.push(text(format!("{}   ·   {}",s(c,"name"),build.map_or("No build",|b|s(b,"name")))).size(15));
                }
            }
            if p.checkpoint.is_some() && self.play.fight.is_none(){
                body=body.push(card_action("Recover interrupted timer",Pocket(Plan)));
            }else if let Some(a)=current{
                body=body.push(text(a.title.clone()).size(20).style(appearance::paint(SAGE)));
                let mut controls=iced::widget::Row::new().spacing(8).align_y(Alignment::Center);
                if let Some(clock)=&self.play.fight{
                    controls=controls.push(text(session::time(clock.seconds())).size(21))
                        .push(if clock.running(){card_action("Pause",Session(Act::Encounter(Control::Pause)))}else{card_action("Resume",Session(Act::Encounter(Control::Start)))})
                        .push(card_action("Stop",Session(Act::Encounter(Control::Stop))));
                    if !st.folded{controls=controls.push(card_action("Open test",Pocket(Record)))}
                }else if let Some(seconds)=a.recorded{
                    controls=controls.push(text(session::time(seconds))).push(card_action("Record results",Pocket(Record)));
                }else{
                    if a.kind.ends_with(" test"){
                        controls=controls.push(card_action("Start timer",Session(Act::Encounter(Control::Start))))
                            .push(card_action("Test",Pocket(Record)));
                    }else{
                        controls=controls.push(card_action("Complete",Session(Act::Complete(p.selected))));
                    }
                    controls=controls.push(card_action("Skip",Session(Act::Skip)));
                }
                body=body.push(controls.wrap());
                if !st.folded{
                    let mut next=p.clone();
                    next.advance();
                    if next.selected!=p.selected{body=body.push(text(format!("Next   ·   {}",next.steps[next.selected].title)).size(15).style(appearance::paint(MUTED)))}
                }
            }else{body=body.push(card_action("Review session",Pocket(Plan)))}
            if !st.folded {
                let notes=self.play.notes.get_or_init(||iced::widget::text_editor::Content::with_text(&p.notes));
                body=body.push(label("Session notes")).push(iced::widget::text_editor(notes).height(104).padding(9)
                    .wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
                    .on_action(|edit|Session(Act::NoteEdit(edit))));
            }
        }else{body=body.push(card_action("Start a session",Pocket(Plan)))}
        if !st.folded {
            if !self.section_hidden(9){
                if let Some(research)=self.pocket_research(){body=body.push(research)}
            }
            if !self.section_hidden(1){
                body=body.push(card_action(if st.checklist{"Hide checklist"}else{"My Checklist"},Pocket(Checklist)));
                if st.checklist{
                    if self.planner.tasks.is_empty(){body=body.push(text("No checklist tasks."))}
                    for (i,t) in self.planner.tasks.iter().enumerate(){
                        body=body.push(crate::keys::checkbox(t.title.clone(),t.done).on_toggle(move|v|Msg::Check(i,v)).width(Fill));
                    }
                }
            }
        }
        column![tools.wrap(),iced::widget::horizontal_rule(1),scrollable(container(body).width(Fill).padding([0,6])).width(Fill).height(Fill).id(scrollable::Id::new("main"))]
            .padding(12).spacing(8).height(Fill).into()
    }
}
