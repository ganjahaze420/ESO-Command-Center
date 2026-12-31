use super::*;
use iced::widget::column;
use crate::player_art::{self as art, Action as A};
use crate::typography::{label as text,px};
use std::borrow::Cow;
use Msg::PlayerArt as SendArt;

fn options(title:&'static str,key:&'static str,choices:&[&str],value:&str)->El<'static>{
    let list=choices.iter().map(|x|x.to_string()).collect::<Vec<_>>();
    let selected=list.iter().find(|x|x.eq_ignore_ascii_case(value)).cloned();
    column![label(title),crate::keys::picker(list,selected,move |s|SendArt(A::Set(key,s)))
        .placeholder("Choose race").padding(8).width(Fill)]
        .spacing(6).width(Fill).into()
}

impl App {
    pub(super) fn banner_character(&self)->Option<&Value>{
        let who=if let Some((id,_))=&self.player_art.draft{id}
            else if self.player_art.selected.is_empty(){&self.tasks.who}
            else{&self.player_art.selected};
        adventurer::featured(&self.reference.data,false,who)
    }

    pub(super) fn banner_settings<'a>(&'a self,c:&'a Value)->Cow<'a,Value>{
        if let Some((id,v))=&self.player_art.draft{
            if c["id"]==id.as_str(){return Cow::Borrowed(v)}
        }
        if c["playerBanner"].is_object(){Cow::Borrowed(&c["playerBanner"])}
        else{Cow::Owned(art::defaults(c))}
    }

    pub(super) fn player_picker(&self)->El<'static>{
        let mut names=vec!["Follow Dashboard".to_string()];
        let mut ids=vec![String::new()];
        for c in self.reference.rows("characters"){
            if !s(c,"id").is_empty(){
                names.push(format!("{}. {} ({})",names.len(),s(c,"name"),s(c,"server")));
                ids.push(s(c,"id").to_owned());
            }
        }
        let chosen=names[ids.iter().position(|id|id==&self.player_art.selected).unwrap_or(0)].clone();
        crate::keys::picker(names.clone(),Some(chosen),move |name:String|{
            let i=names.iter().position(|n|n==&name).unwrap_or(0);
            SendArt(A::Feature(ids[i].clone()))
        }).width(245).text_size(15).padding(8).into()
    }

    pub(super) fn player_illustration(&self,c:&Value,b:&Value,v:&Value,handle:image::Handle,fallback:El<'static>)->El<'static>{
        let width=(self.window_width-SIDEBAR-if self.compact(){32.}else{64.}).max(320.);
        let picture=image(handle).width(Fill).height(width/2.8).content_fit(iced::ContentFit::Cover);
        if width<px(16)*38.{return column![picture,fallback].spacing(8).into()}
        let small=width<px(16)*58.;
        let role=if s(b,"role").is_empty(){s(c,"role")}else{s(b,"role")};
        let identity=[s(v,"race"),s(c,"className"),role,s(c,"server")].into_iter()
            .filter(|x|!x.is_empty()).collect::<Vec<_>>().join("   ·   ");
        let mut info=column![
            text(s(c,"name").to_owned()).font(crate::typography::HEADING)
                .size(px(if small{25}else if width<1150. || s(c,"name").chars().count()>16{32}else{41})).color(INK),
            text(identity).size(px(if small{15}else{18})).color(INK)
        ].spacing(if small{7}else{12});
        if !s(b,"name").is_empty(){
            info=info.push(text(s(b,"name").to_owned()).font(crate::typography::HEADING)
                .size(px(if small{19}else{25})).color(SAGE));
        }
        let mut gear=Vec::new();
        if let Some(i)=art::weapon(b){gear.push(art::WEAPONS[i].to_owned())}
        if let Some(i)=art::armor(b){gear.push(format!("{} armor",art::ARMOR[i]))}
        if !gear.is_empty(){info=info.push(text(gear.join("   ·   ")).size(px(if small{15}else{18})).color(INK))}
        let panel=container(scrollable(info).height(iced::Length::Shrink).width(Fill))
            .width(width*0.46).padding(if small{14}else{24}).center_y(Fill)
            .style(|_|container::Style{background:Some(Color::from_rgba(0.02,0.04,0.02,0.57).into()),..Default::default()});
        container(iced::widget::stack![picture,panel].width(Fill)).padding(1)
            .style(|theme|surface(theme,BG,EDGE)).into()
    }

    pub(super) fn banner_controls(&self)->Option<El<'static>>{
        let c=self.banner_character()?;
        let id=s(c,"id");
        if id.is_empty(){return None}
        let Some((_,v))=&self.player_art.draft else{
            let mut line=row![].align_y(Alignment::Center).spacing(12);
            if !c["playerBanner"].is_object() && s(c,"race").is_empty(){
                line=line.push(text("Choose a race and appearance to show a player banner.").size(px(15)).width(Fill));
            }else{line=line.push(horizontal_space())}
            return Some(line.push(card_action("Customize banner",SendArt(A::Edit(id.to_owned())))).into())
        };
        let mut body=column![widget_heading("Banner appearance")].spacing(12);
        let mode=s(v,"bannerMode");
        let mut modes=row![].spacing(9);
        for (key,title) in [("Illustration","Artwork"),("Custom","Screenshot"),("Minimal","No banner")]{
            modes=modes.push(crate::keys::button(text(title)).padding([7,12])
                .style(if mode==key{button::primary}else{button::secondary})
                .on_press(SendArt(A::Set("bannerMode",key.to_string()))));
        }
        body=body.push(modes.wrap());
        if mode=="Illustration"{
            let mut armor=vec![art::AUTO];armor.extend(art::ARMOR);
            let mut weapons=vec![art::AUTO];weapons.extend(art::WEAPONS);
            let value=|k:&str|v[k].as_str().unwrap_or(art::AUTO);
            let identity=row![options("Race","race",&art::RACES,s(v,"race")),options("Appearance","look",&art::LOOKS,s(v,"look"))].spacing(12).width(Fill);
            let kit=row![options("Armor","armor",&armor,value("armor")),options("Weapon","weapon",&weapons,value("weapon"))].spacing(12).width(Fill);
            if self.window_width>=1320. && px(16)<=18.{body=body.push(row![identity,kit].spacing(12))}
            else{body=body.push(identity).push(kit)}
            let active=if self.section_hidden(7){""}else{player::active_id(&self.reference.data,c)};
            let build=self.reference.rows("playerBuilds").iter().find(|b|!active.is_empty() && b["id"]==active && b["characterId"]==c["id"]).unwrap_or(&Value::Null);
            if let Some((_,_,ai,wi))=art::selection(v,build){
                body=body.push(text(format!("Preview   ·   {} armor   ·   {}",art::ARMOR[ai],art::WEAPONS[wi])).size(px(16)).color(SAGE));
            }
            body=body.push(text("Follow build uses Bar 1 and the most common armor weight. Missing equipment uses a default illustration. Only the picture changes.").size(px(15)).style(appearance::paint(MUTED)));
        }else if mode=="Custom"{
            let mut tools=row![card_action("Choose screenshot",SendArt(A::Import))].spacing(10);
            if !s(v,"bannerJpeg").is_empty(){
                tools=tools.push(card_action("Remove screenshot",SendArt(A::Remove)));
                for (i,value) in companions::banner::crop(v).into_iter().enumerate(){
                    let bounds=if i==0{100..=300}else{0..=100};
                    body=body.push(row![text(format!("{}   {}%",["Zoom","Horizontal","Vertical"][i],value)).width(175),
                        iced::widget::slider(bounds,value,move|n|SendArt(A::Crop(i,n)))].align_y(Alignment::Center));
                }
            }
            body=body.push(tools.wrap());
        }
        body=body.push(row![horizontal_space(),card_action("Cancel",SendArt(A::Cancel)),
            crate::keys::button(text("Save banner")).padding([8,14]).style(button::primary).on_press(SendArt(A::Save))]
            .align_y(Alignment::Center).spacing(12));
        Some(card(body))
    }
}
