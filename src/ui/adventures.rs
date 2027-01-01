use super::*;
use crate::{adventures::{self as journal_book,Action as A},companions::rows,typography::{label as text,px}};
use iced::widget::{column,text_editor};
use chrono::Datelike;
use Msg::Adventure as send;

fn act(name:&'static str,a:A)->El<'static>{card_action(name,send(a))}
fn btn(name:impl Into<String>,a:A,on:bool)->El<'static>{
    crate::keys::button(text(name.into()).size(px(16))).style(if on{button::primary}else{button::secondary})
        .padding([8,13]).on_press(send(a)).into()
}
pub(super) fn new_button()->El<'static>{btn("+ New entry",A::New,true)}
fn field(e:&Value,k:&'static str,title:&'static str)->El<'static>{
    column![label(title),text_input(title,s(e,k)).padding(9).on_input(move|x|send(A::Field(k,x)))].spacing(5).width(Fill).into()
}
fn meta(e:&Value)->String{
    ["date","location","category"].iter().map(|k|s(e,k)).filter(|x|!x.is_empty()).collect::<Vec<_>>().join("   ·   ")
}
fn party(e:&Value)->String{
    ["characterName","companionName"].iter().map(|k|s(e,k)).filter(|x|!x.is_empty()).collect::<Vec<_>>().join("   ·   ")
}
fn clip(x:&str,n:usize)->String{
    let mut it=x.chars();let mut s=it.by_ref().take(n).collect::<String>();
    if it.next().is_some(){s.push('…')}s
}
fn star(e:&Value)->El<'static>{
    btn(if e["star"]==true{"★"}else{"☆"},A::Star(s(e,"id").into()),e["star"]==true)
}
fn cover(e:&Value)->usize{e["cover"].as_u64().unwrap_or(0) as usize}

impl App{
    pub(super) fn latest_adventure(&self)->El<'static>{
        let mut body=column![widget_heading("Latest adventure")].spacing(9);
        if let Some(e)=journal_book::latest(&self.reference.data){
            body=body.push(image(self.adventure_art(e,cover(e),false)).width(Fill).height(86).content_fit(iced::ContentFit::Cover))
                .push(text(clip(s(e,"title"),60)).font(crate::typography::HEADING).size(px(20)))
                .push(text(clip(&meta(e),64)).size(px(14)).color(GOLD))
                .push(act("Read entry",A::Latest));
        }else{body=body.push(act("Write first entry",A::Latest))}
        card(body)
    }
    pub(super) fn photo_viewer(&self)->Option<El<'static>>{
        let st=&self.adventures;
        let e=st.draft.as_ref().or_else(||self.reference.rows("adventures").iter()
            .find(|e|Some(s(e,"id"))==st.detail.as_deref()))?;
        let n=journal_book::photos(&self.reference.data,e).len();
        let i=st.photo.min(n.saturating_sub(1));
        let mut controls=row![btn("Close  ·  Esc",A::Viewer(false),true),horizontal_space()].spacing(12).align_y(Alignment::Center);
        if n>1{
            controls=controls.push(act("Previous",A::ShowPhoto((i+n-1)%n)))
                .push(text(format!("{} / {n}",i+1))).push(act("Next",A::ShowPhoto((i+1)%n)));
        }
        Some(column![controls,image(self.adventure_art(e,i,true)).width(Fill).height(Fill)
            .content_fit(iced::ContentFit::Contain)].padding(14).spacing(12).width(Fill).height(Fill).into())
    }
    fn adventure_art(&self,e:&Value,photo:usize,large:bool)->image::Handle{
        use std::hash::{Hash,Hasher,DefaultHasher};
        use base64::{engine::general_purpose::STANDARD,Engine};
        let photos=journal_book::photos(&self.reference.data,e);
        let custom=photos.get(photo).or(photos.first());
        let zones=&session_view::SCENES;
        let zone=zones.iter().find(|(name,_)|name.eq_ignore_ascii_case(s(e,"location").trim())).unwrap_or(&zones[0]);
        let mut key=DefaultHasher::new();
        large.hash(&mut key);custom.unwrap_or(&zone.0).hash(&mut key);
        let key=key.finish();
        let mut cache=self.adventures.cache.borrow_mut();
        if let Some((_,h))=cache.iter().find(|(k,_)|*k==key){return h.clone()}
        let art=custom.filter(|p|p.len()<=4_000_000).and_then(|v|STANDARD.decode(v).ok())
            .and_then(|b|companions::decode(&b).ok()).unwrap_or_else(||::image::load_from_memory(zone.1).expect("Bundled zone"));
        let rgba=if large{art.into_rgba8()}else{art.thumbnail(480,250).into_rgba8()};
        let h=image::Handle::from_rgba(rgba.width(),rgba.height(),rgba.into_raw());
        if cache.len()>=10{cache.pop_front();}
        cache.push_back((key,h.clone()));h
    }

    fn journal_cover(&self,e:&Value,photo:usize,full:bool)->El<'static>{
        let height=if full{(self.window_width*0.29).clamp(230.,450.)}else{(self.window_width*0.23).clamp(192.,350.)};
        let art=image(self.adventure_art(e,photo,true)).width(Fill).height(height)
            .content_fit(if full && !journal_book::photos(&self.reference.data,e).is_empty(){iced::ContentFit::Contain}else{iced::ContentFit::Cover});
        if full{return art.into()}
        let caption=column![
            text(clip(&meta(e),64)).size(px(14)).color(GOLD),
            text(clip(s(e,"title"),55)).font(crate::typography::HEADING).size(px(if self.window_width<1120.{24}else{32})).color(INK),
            text(clip(&party(e),60)).size(px(16)).color(INK)
        ].spacing(7);
        let shade=container(caption).padding(17).width(Fill)
            .style(|_|container::Style{background:Some(Color::from_rgba(0.02,0.04,0.025,0.77).into()),..Default::default()});
        iced::widget::stack![art,container(shade).align_bottom(Fill)].width(Fill).height(height).into()
    }

    fn picture_tools(&self,e:&Value,edit:bool)->El<'static>{
        let n=journal_book::photos(&self.reference.data,e).len();
        let i=self.adventures.photo.min(n.saturating_sub(1));
        let mut tools=row![].spacing(9).align_y(Alignment::Center);
        if n>1{
            tools=tools.push(act("Previous",A::ShowPhoto((i+n-1)%n))).push(text(format!("{} / {n}",i+1)))
                .push(act("Next",A::ShowPhoto((i+1)%n)));
        }
        tools=tools.push(act("Full screen",A::Viewer(true)));
        if edit{
            tools=tools.push(act("+ Screenshot",A::Photo));
            if n>0{
                if i!=cover(e){tools=tools.push(act("Use as cover",A::Cover))}
                else{tools=tools.push(text("Cover").color(SAGE))}
                tools=tools.push(act("Remove photo",A::RemovePhoto))
            }
        }
        tools.wrap().into()
    }

    fn adventure_editor(&self,e:&Value)->El<'_>{
        let st=&self.adventures;
        let zones=session_view::SCENES.iter().map(|x|x.0.to_string()).collect::<Vec<_>>();
        let selected=zones.iter().find(|z|z.eq_ignore_ascii_case(s(e,"location"))).cloned();
        let scene=crate::keys::picker(zones,selected,|z:String|send(A::Field("location",z)))
            .placeholder("Choose scenery").width(Fill).padding(9);
        let mut collection=row![field(e,"category","Collection (optional)")].spacing(12).align_y(Alignment::End);
        let names=journal_book::collections(&self.reference.data).into_keys().collect::<Vec<_>>();
        if !names.is_empty(){
            collection=collection.push(crate::keys::picker(names,None,|name:String|send(A::Field("category",name)))
                .placeholder("Use existing collection").padding(9).width(Fill));
        }
        let mut body=column![
            row![widget_heading(if e["id"].is_null(){"New adventure"}else{"Edit adventure"}),horizontal_space(),
                act("Cancel",A::Cancel),btn("Save entry",A::Save,true)].spacing(12).align_y(Alignment::Center),
            self.journal_cover(e,st.photo,true),self.picture_tools(e,true),
            row![field(e,"title","Title"),container(field(e,"date","Date · YYYY-MM-DD")).width(200)].spacing(12),
            row![field(e,"location","Zone or location"),column![label("Zone artwork"),scene].spacing(5).width(Fill)].spacing(12),
            row![field(e,"characterName","Character"),field(e,"companionName","Companion")].spacing(12),
            collection,
            label("Your story"),text_editor(&st.story).height(245).padding(12).wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
                .on_action(|edit|send(A::Write(edit)))
        ].spacing(12);
        if !s(e,"session").is_empty(){body=body.push(text("Editing this story leaves the original session and reports unchanged.").size(px(15)))}
        body=body.push(row![horizontal_space(),act("Cancel",A::Cancel),btn("Save entry",A::Save,true)].spacing(12));
        card(body)
    }

    fn adventure_links(&self,e:&Value)->El<'static>{
        let d=&self.reference.data;
        let mut links=row![].spacing(9);
        if journal_book::linked(d,e).is_some(){
            links=links.push(act("Session recap",A::Recap(s(e,"session").into())))
        }
        for step in rows(e,"activities"){
            let id=s(step,"report");
            let companion=step["companion"]==true;
            if !id.is_empty() && rows(d,journal::key(companion)).iter().any(|r|r["id"]==id){
                links=links.push(crate::keys::button(text(format!("{} report",s(step,"title"))).size(px(15)))
                    .padding([7,10]).style(button::secondary).on_press(Msg::Find(find::Action::Report(companion,id.into()))));
            }
        }
        links.wrap().into()
    }

    fn adventure_detail(&self,e:&Value)->El<'static>{
        if self.adventures.deleting{
            return card(column![widget_heading("Delete this adventure?"),text(s(e,"title").to_string()),
                text("Restore this entry and its photos from Settings → Recently Deleted for 30 days. Your session, reports and Notes stay intact."),
                row![act("Keep entry",A::Ask(false)),crate::keys::button(text("Delete entry")).padding(9)
                    .style(button::danger).on_press(send(A::Delete))].spacing(14)].spacing(14))
        }
        let mut body=column![
            row![act("Back to journal",A::Back),horizontal_space(),star(e),act("Edit",A::Edit),act("Delete",A::Ask(true))].spacing(10),
            self.journal_cover(e,self.adventures.photo,true),self.picture_tools(e,false),
            text(meta(e)).color(GOLD),text(s(e,"title").to_owned()).size(px(30)).font(crate::typography::HEADING),
            text(party(e)).color(SAGE)
        ].spacing(12);
        let builds=[s(e,"buildName"),s(e,"companionBuild")].into_iter().filter(|s|!s.is_empty()).collect::<Vec<_>>().join("   ·   ");
        if !builds.is_empty(){body=body.push(text(builds))}
        if !s(e,"notes").is_empty(){body=body.push(text(s(e,"notes").to_owned()).size(px(18)))}
        if !s(e,"session").is_empty(){
            let seconds=e["seconds"].as_u64().unwrap_or(0);
            let mut stats=row![widget_heading("Session highlights")].spacing(14).align_y(Alignment::Center);
            if seconds>0{stats=stats.push(text(session::time(seconds)))}
            if let Some(g)=e["gold"].as_array().filter(|g|g.len()==2){
                stats=stats.push(text(format!("Income  {}    Spent  {}",economy::gold(g[0].as_i64().unwrap_or(0) as i128),economy::gold(g[1].as_i64().unwrap_or(0) as i128))))
            }
            body=body.push(iced::widget::horizontal_rule(1)).push(stats.wrap());
            for a in rows(e,"activities"){
                let (state,color)=if a["done"]==true{("Completed",SAGE)}else if a["skipped"]==true{("Skipped",GOLD)}else{("Open",MUTED)};
                body=body.push(row![text(s(a,"title").to_owned()).width(Fill),text(state).color(color)].spacing(10))
            }
            body=body.push(self.adventure_links(e));
        }
        card(body)
    }

    fn adventure_calendar(&self,items:&[&Value])->El<'static>{
        let st=&self.adventures;
        let month=st.month(&self.reference.data);
        let mut body=column![row![text(month.format("%B %Y").to_string()).font(crate::typography::HEADING).size(px(22)).width(Fill),
            act("Previous",A::Month(-1)),act("Today",A::Month(0)),act("Next",A::Month(1))].spacing(9).align_y(Alignment::Center)].spacing(8);
        let mut names=iced::widget::Row::new().spacing(6);
        for name in ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"]{names=names.push(text(name).width(Fill).center())}
        body=body.push(names);
        let offset=month.weekday().num_days_from_monday() as usize;
        for week in 0..6{
            let mut line=iced::widget::Row::new().spacing(6);
            let mut visible=false;
            for col in 0..7{
                let day=(7*week+col+1usize).saturating_sub(offset);
                if let Some(dt)=month.with_day(day as u32){
                    visible=true;
                    let key=dt.to_string();
                    let count=items.iter().filter(|e|e["date"]==key).count();
                    let selected=key==st.day;
                    let title=if count>0{format!("{day} · {count}")}else{day.to_string()};
                    line=line.push(crate::keys::button(text(title).size(px(15)).width(Fill).center())
                        .padding(8).width(Fill).style(if selected{button::primary}else if count>0{button::secondary}else{button::text})
                        .on_press(send(A::Day(if selected{String::new()}else{key}))));
                }else{line=line.push(horizontal_space())}
            }
            if visible{body=body.push(line)}
        }
        let summary=|prefix:&str|{
            let mut count=0;let mut seconds=0u64;let mut zones=std::collections::HashSet::new();let mut gold=0i128;
            for e in items.iter().filter(|e|s(e,"date").starts_with(prefix)){
                count+=1;seconds=seconds.saturating_add(e["seconds"].as_u64().unwrap_or(0));
                if !s(e,"location").is_empty(){zones.insert(s(e,"location"));}
                gold+=e["gold"][0].as_i64().unwrap_or(0) as i128;
            }
            format!("{count} adventures   ·   {} zones   ·   {} tracked   ·   {} earned",zones.len(),session::time(seconds),economy::gold(gold))
        };
        body=body.push(iced::widget::horizontal_rule(1)).push(label("MONTH IN REVIEW")).push(text(summary(&month.format("%Y-%m").to_string())))
            .push(label("YEAR IN REVIEW")).push(text(summary(&month.format("%Y").to_string())));
        card(body)
    }

    pub(super) fn adventure_view(&self)->El<'_>{
        let st=&self.adventures;
        if let Some(e)=&st.draft{return self.adventure_editor(e)}
        let all=self.reference.rows("adventures");
        if let Some(id)=&st.detail{
            if let Some(e)=all.iter().find(|e|e["id"]==id.as_str()){return self.adventure_detail(e)}
            return act("Back to journal",A::Back)
        }
        let mut tabs=row![].spacing(9);
        for (i,name) in ["Timeline","Gallery","Calendar","Collections"].into_iter().enumerate(){
            tabs=tabs.push(btn(name,A::Tab(i),st.tab==i))
        }
        let mut body=column![tabs.wrap(),row![
            text_input("Search stories, characters, zones or activities…",&st.q).padding(10).on_input(|q|send(A::Query(q))),
            btn("★ Favorites",A::Favorites,st.favorites)].spacing(12).align_y(Alignment::Center)].spacing(15);
        let q=st.q.trim().to_lowercase();
        let mut items=all.iter().filter(|e|(!st.favorites || e["star"]==true) && (q.is_empty() || journal_book::matches(e,&q))).collect::<Vec<_>>();
        items.sort_by(|a,b|s(b,"date").cmp(s(a,"date")));
        if st.tab==2{
            body=body.push(self.adventure_calendar(&items));
            let filter=if st.day.is_empty(){st.month(&self.reference.data).format("%Y-%m").to_string()}else{st.day.clone()};
            items.retain(|e|s(e,"date").starts_with(&filter));
        }
        if st.tab==3{
            let groups=journal_book::collections(&self.reference.data);
            let mut bar=row![btn("All",A::Collection(String::new()),st.collection.is_empty())].spacing(9);
            for (k,n) in groups{bar=bar.push(btn(format!("{k}   ·   {n}"),A::Collection(k.clone()),st.collection==k))}
            body=body.push(text("Give an entry a collection name to group related adventures.").size(px(15))).push(bar.wrap());
            if !st.collection.is_empty(){
                if st.managing{
                    let panel=if st.ungroup{
                        column![text(format!("Delete “{}” from all entries? Stories and photos will stay in the journal.",st.collection)),
                            row![act("Cancel",A::AskUngroup(false)),crate::keys::button(text("Delete collection")).style(button::danger).on_press(send(A::Ungroup))].spacing(14)]
                    }else{
                        column![text_input("Collection name",&st.rename).on_input(|n|send(A::Rename(n))).padding(10).on_submit(send(A::ApplyName)),
                            row![act("Cancel",A::Manage(false)),btn("Rename",A::ApplyName,true),horizontal_space(),act("Delete collection",A::AskUngroup(true))].spacing(12)]
                    };
                    body=body.push(card(panel.spacing(12)))
                }else{body=body.push(act("Manage collection",A::Manage(true)))}
            }
            items.retain(|e|st.collection.is_empty() || e["category"]==st.collection);
        }
        if items.is_empty(){
            body=body.push(card(column![
                widget_heading(if all.is_empty(){"Your first adventure"}else{"No matching entries"}),
                text(if all.is_empty(){"Start a story here or choose Save to Adventure Journal from a session recap."}else{"Choose another date, collection or search term."}),
                new_button()].spacing(14)));
            return body.into()
        }
        let start=st.offset.min((items.len()-1)/6*6);
        let page=&items[start..(start+6).min(items.len())];
        if st.tab==1{
            let cols=if self.window_width>=1450.{3}else{2};
            for chunk in page.chunks(cols){
                let mut line=iced::widget::Row::new().spacing(12);
                for e in chunk{
                    let pic=image(self.adventure_art(e,cover(e),false)).width(Fill).height(158).content_fit(iced::ContentFit::Cover);
                    let cell=column![pic,text(clip(s(e,"title"),48)).font(crate::typography::HEADING).size(px(20)),text(meta(e)).size(px(14))].spacing(8).width(Fill);
                    line=line.push(crate::keys::button(cell).padding(9).width(Fill).style(button::text)
                        .on_press(send(A::Open(s(e,"id").into()))));
                }
                for _ in chunk.len()..cols{line=line.push(horizontal_space())}
                body=body.push(line)
            }
        }else{
            for (i,e) in page.iter().enumerate(){
                let open=A::Open(s(e,"id").into());
                if i==0 && st.tab==0{
                    let mut hero=column![self.journal_cover(e,cover(e),false)].spacing(12);
                    if !s(e,"notes").is_empty(){hero=hero.push(text(clip(s(e,"notes"),240)))}
                    hero=hero.push(row![btn("Read entry",open,true),self.adventure_links(e),star(e)].spacing(10).align_y(Alignment::Center).wrap());
                    body=body.push(card(hero))
                }else{
                    let pic=image(self.adventure_art(e,cover(e),false)).width(if self.window_width<1160.{148}else{246}).height(110).content_fit(iced::ContentFit::Cover);
                    let info=column![text(meta(e)).size(px(14)).color(GOLD),text(clip(s(e,"title"),64)).font(crate::typography::HEADING).size(px(21)),text(party(e)).size(px(15))].width(Fill).spacing(7);
                    body=body.push(card(row![pic,info,act("Open",open),star(e)].spacing(12).align_y(Alignment::Center)));
                }
            }
        }
        if items.len()>6{
            let mut nav=row![text(format!("{}–{} of {}",start+1,start+page.len(),items.len())).width(Fill)].spacing(9);
            if start>0{nav=nav.push(act("Newer",A::Page(start-6)))}
            if start+6<items.len(){nav=nav.push(act("Older",A::Page(start+6)))}
            body=body.push(nav);
        }
        body.into()
    }
}
