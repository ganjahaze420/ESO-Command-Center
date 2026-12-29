use super::*;
use crate::typography::{label as text, px};
use iced::widget::column;

fn featured<'a>(data: &'a Value, companion: bool, who: &str) -> Option<&'a Value> {
    let rows = companions::rows(data, if companion { "companions" } else { "characters" });
    rows.iter().find(|v| {
        if companion { v["favorite"] == true } else { !who.is_empty() && v["id"] == who }
    }).or_else(|| rows.first())
}

fn details(parts: &[&str]) -> String {
    parts.iter().copied().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("   ·   ")
}

impl App {
    pub(super) fn featured_profile(&self, companion: bool) -> Option<El<'static>> {
        if self.section_hidden(if companion { 6 } else { 5 }) { return None; }
        let data = &self.reference.data;
        let c = featured(data, companion, &self.tasks.who)?;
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
                if !s(c, key).is_empty() { badges.push(format!("{title} {}", s(c, key))); }
            }
            if !badges.is_empty() {
                info = info.push(text(badges.join("   ·   ")).style(appearance::paint(MUTED)));
            }
        }
        let weapon = if companion { companions::current_weapon(c) } else { String::new() };
        let summary = details(&[s(build, "name"), &weapon]);
        if !summary.is_empty() {
            info = info.push(text(summary).font(crate::typography::BUTTON).style(appearance::paint(SAGE)));
        }
        let side = if self.compact() { 54. } else { 86. };
        let badge: El<'static> = if companion {
            companion_view::face(c, self.companions.photos.get(s(c, "id")), side)
        } else {
            image(navigation::icon(16, self.scheme().gold)).width(40).height(40).into()
        };
        Some(card(row![badge, info].spacing(18).align_y(Alignment::Center)))
    }

    pub(super) fn latest_report(&self, companion: bool) -> Option<El<'static>> {
        let page = if companion { 15 } else { 8 };
        let record = self.reference.rows(PAGES[page].1).iter()
            .find(|v| !s(v, "id").is_empty())?;
        let title = journal::title(record);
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
        assert_eq!(featured(&data, false, "d").unwrap()["id"], "d");
        assert_eq!(featured(&data, false, "").unwrap()["id"], "c");
        assert!(featured(&Value::Null, true, "").is_none());
    }
}
