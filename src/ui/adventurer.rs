use super::*;
use crate::typography::{label as text, px};
use iced::widget::column;

pub(super) fn featured<'a>(data: &'a Value, companion: bool, who: &str) -> Option<&'a Value> {
    let rows = companions::rows(data, if companion { "companions" } else { "characters" });
    if companion && !who.is_empty() {
        if let Some(c) = rows.iter().find(|v| v["id"] == who) { return Some(c); }
    }
    rows.iter().find(|v| {
        if companion { v["favorite"] == true } else { !who.is_empty() && v["id"] == who }
    }).or_else(|| rows.first())
}

fn details(parts: &[&str]) -> String {
    parts.iter().copied().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("   ·   ")
}

pub(super) fn companion_picker(data: &Value, selected: &str) -> El<'static> {
    let mut names = vec!["Follow favorites".to_owned()];
    let mut ids = vec![String::new()];
    for c in companions::rows(data, "companions") {
        if !s(c, "id").is_empty() {
            names.push(format!("{}. {}", names.len(), s(c, "name")));
            ids.push(s(c, "id").to_owned());
        }
    }
    let current = names[ids.iter().position(|id| id == selected).unwrap_or(0)].clone();
    let picker = crate::keys::picker(names.clone(), Some(current), move |name: String| {
        let i = names.iter().position(|n| n == &name).unwrap_or(0);
        Msg::Companion(companions::Action::Feature(ids[i].clone()))
    }).width(iced::Length::Fixed(245.)).text_size(15).padding(8);
    picker.into()
}

pub(super) fn stat(c: &Value, key: &str) -> String {
    match &c[key] {
        Value::Number(n) => n.to_string(),
        Value::String(v) if !v.trim().is_empty() => v.clone(),
        _ => "—".into(),
    }
}

pub(super) fn rapport_meter(c: &Value) -> Option<El<'static>> {
    let tier=stat(c,"rapport");
    ["Disdainful","Irritated","Wary","Cordial","Friendly","Close","Allied","Companion"]
        .iter().position(|name| *name == tier)
        .map(|rank| meter(rank as f32 * 100. / 7., SAGE))
}

impl App {
    fn illustrated_profile(&self, c: &Value, handle: image::Handle, fallback: El<'static>) -> El<'static> {
        let width = if self.window_width < 940. { 680. } else { self.window_width - SIDEBAR }
            - if self.compact() { 32. } else { 64. };
        let art = image(handle).width(Fill).height((width / 2.8).max(px(244)))
            .content_fit(iced::ContentFit::Cover);
        let build = companions::active(c);
        let name = stat(c, "name");
        let identity = details(&[s(c, "className"), companions::role(c), s(c, "server")]);
        let title = if build.is_null() { "No active build".to_string() } else { stat(build,"name") };
        let weapon = companions::current_weapon(c);
        // Use the same layout for the entire roster at a given viewport and text scale.
        // The text panel wraps inside its own half of the banner.
        let small = width < px(16) * 56.;
        if width < px(16) * 38. {
            return column![art, fallback].spacing(6).into();
        }
        let large = width >= px(16)*67.;
        let mut stats = column![].spacing(if small {4} else if large {12} else {7});
        if c["favorite"] == true {
            stats = stats.push(text("★  Favorite").size(px(16)).color(GOLD));
        }
        let name_size = if small {26} else if name.chars().count() > 15 {32} else if large {44} else {36};
        stats = stats.push(text(name).size(px(name_size)).font(crate::typography::HEADING).color(INK))
            .push(text(details(&[&format!("Level {}",stat(c,"level")), &identity])).size(px(if small {15} else {20})).color(INK));
        if !weapon.is_empty() && !title.to_lowercase().contains(&weapon.to_lowercase()) {
            stats=stats.push(text(weapon).size(px(if small {15} else {18})).color(INK));
        }
        stats=stats.push(text(title).font(crate::typography::HEADING).size(px(if small {18} else {24})).color(GOLD));
        let rapport = stat(c,"rapport");
        stats=stats.push(row![text("Rapport").size(px(if small {16} else {19})).color(INK),
            text(rapport.clone()).size(px(if small {16} else {19})).color(SAGE)].spacing(16));
        // Stored rapport is a tier. Never infer points within the tier.
        if let Some(bar) = rapport_meter(c) {stats=stats.push(bar);}
        let panel=container(iced::widget::scrollable(stats).height(iced::Length::Shrink).width(Fill)).padding(if small {12} else {22}).width(width * if small {0.48} else {0.42}).center_y(Fill)
            .style(|_|container::Style{background:Some(Color::from_rgba(0.02,0.04,0.02,0.32).into()),..Default::default()});
        container(iced::widget::stack![art,panel].width(Fill))
            .style(|theme|surface(theme,BG,EDGE)).padding(1).into()
    }

    pub(super) fn featured_profile(&self, companion: bool) -> Option<El<'static>> {
        if self.section_hidden(if companion { 6 } else { 5 }) { return None; }
        let data = &self.reference.data;
        let c = if companion {featured(data,true,&self.companions.featured)?}else{self.banner_character()?};
        let build = if companion {
            companions::active(c)
        } else if !self.section_hidden(7) {
            let id = player::active_id(data, c);
            companions::rows(data, "playerBuilds").iter()
                .find(|b| !id.is_empty() && b["id"] == id && b["characterId"] == c["id"])
                .unwrap_or(&Value::Null)
        } else { &Value::Null };
        let role = if companion { companions::role(c) } else if s(build, "role").is_empty() {
            s(c, "role")
        } else { s(build, "role") };
        let stats = details(&[s(c, "className"), role, s(c, "server")]);
        let favorite = companion && c["favorite"] == true;
        let mut info = column![
            label(if favorite { "FAVORITE COMPANION" } else if companion { "COMPANION" } else { "CHARACTER" }),
            text(s(c, "name").to_owned()).size(px(26)).font(crate::typography::HEADING),
        ].width(Fill).spacing(6);
        if !stats.is_empty() { info = info.push(text(stats)); }
        if companion {
            let mut badges = Vec::new();
            for (key, title) in [("level", "Level"), ("rapport", "Rapport")] {
                badges.push(format!("{title} {}", stat(c, key)));
            }
            if !badges.is_empty() {
                info = info.push(text(badges.join("   ·   ")).style(appearance::paint(MUTED)));
            }
        }
        let weapon = if companion { companions::current_weapon(c) } else {
            player_art::weapon(build).map(|i|player_art::WEAPONS[i].to_owned()).unwrap_or_default()
        };
        let summary = details(&[s(build, "name"), &weapon]);
        if !summary.is_empty() {
            info = info.push(text(summary).font(crate::typography::BUTTON).style(appearance::paint(SAGE)));
        }
        if companion {
            if let Some(bar)=rapport_meter(c) {info=info.push(bar);}
        }
        let side = if self.compact() { 54. } else { 86. };
        let badge: El<'static> = if companion {
            companion_view::face(c, self.companions.photos.get(s(c, "id")), side)
        } else {
            image(navigation::icon(16, self.scheme().gold)).width(40).height(40).into()
        };
        let mut profile = card(row![badge, info].spacing(18).align_y(Alignment::Center));
        if companion {
            if let Some(handle) = self.companions.banners.get(c) {
                profile = self.illustrated_profile(c, handle, profile);
            }
        }
        if !companion {
            let settings=self.banner_settings(c);
            if let Some(handle)=self.player_art.get(&settings,build){
                return Some(self.player_illustration(c,build,&settings,handle,profile));
            }
        }
        Some(profile)
    }

    pub(super) fn latest_report(&self, companion: bool) -> Option<El<'static>> {
        let page = if companion { 15 } else { 8 };
        let record = self.reference.rows(PAGES[page].1).iter()
            .filter(|v| !s(v, "id").is_empty())
            .max_by_key(|v| (s(v,"date"),s(v,"updatedAt")))?;
        let title = journal::title(record);
        if companion {
            let build=&record["companionBuildSnapshot"];
            let mut line=row![image(navigation::ledger(navigation::Ledger::Beast,self.scheme().gold)).width(42).height(42),
                column![text(title.clone()).size(px(22)).font(crate::typography::HEADING),
                text(details(&[s(build,"name"),s(record,"date")])).style(appearance::paint(MUTED))]
                .spacing(5).width(iced::Length::FillPortion(2))].spacing(14).align_y(Alignment::Center);
            let mut metrics = row![].spacing(12).align_y(Alignment::Center).width(Fill);
            for (caption,result) in companion_view::history_highlights(record,s(build,"role")) {
                metrics=metrics.push(column![text(caption).size(px(15)),
                    text(result).font(crate::typography::HEADING).size(px(24)).style(appearance::paint(SAGE))]
                    .spacing(5).width(Fill));
            }
            let report=card_action("View report", Msg::Find(find::Action::Report(true,s(record,"id").to_owned())));
            let mut summary=column![widget_heading("Last encounter")].spacing(13);
            if self.window_width < 1200. || px(16)>18. {
                summary=summary.push(line.push(report)).push(metrics);
            } else {
                line=line.push(container(metrics).width(iced::Length::FillPortion(5)));
                summary=summary.push(line.push(report));
            }
            return Some(card(summary));
        }
        let mut summary = column![widget_heading(if companion { "Latest companion test" } else { "Latest player test" }),
            text(title.clone())].spacing(5).width(Fill);
        let date = s(record, "date");
        if !date.is_empty() && date != title {
            summary = summary.push(text(date.to_owned()).size(px(14)).style(appearance::paint(MUTED)));
        }
        let open = card_action("View report", Msg::Find(find::Action::Report(companion, s(record,"id").to_owned())));
        Some(card(row![summary, open].spacing(12).align_y(Alignment::Center)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn homes_follow_favorites_and_character_filter() {
        let data = serde_json::json!({
            "companions":[{"id":"a"},{"id":"b","favorite":true}],
            "characters":[{"id":"c"},{"id":"d"}]
        });
        assert_eq!(featured(&data, true, "").unwrap()["id"], "b");
        assert_eq!(featured(&data, true, "a").unwrap()["id"], "a");
        assert_eq!(featured(&data, true, "gone").unwrap()["id"], "b");
        assert_eq!(featured(&data, false, "d").unwrap()["id"], "d");
        assert_eq!(featured(&data, false, "").unwrap()["id"], "c");
        assert!(featured(&Value::Null, true, "").is_none());
    }
}
