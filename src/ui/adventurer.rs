use super::*;
use crate::typography::{label as text, px};
use iced::widget::column;

fn featured<'a>(data: &'a Value, companion: bool, who: &str) -> Option<&'a Value> {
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

fn companion_picker(data: &Value, selected: &str) -> El<'static> {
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
    row![label("FEATURED COMPANION"), horizontal_space(), picker]
        .spacing(10).align_y(Alignment::Center).into()
}

fn stat(c: &Value, key: &str) -> String {
    match &c[key] {
        Value::Number(n) => n.to_string(),
        Value::String(v) if !v.trim().is_empty() => v.clone(),
        _ => "—".into(),
    }
}

impl App {
    fn illustrated_profile(&self, c: &Value, handle: image::Handle, fallback: El<'static>) -> El<'static> {
        let width = if self.window_width < 940. { 680. } else { self.window_width - SIDEBAR }
            - if self.compact() { 32. } else { 64. };
        let art = image(handle).width(Fill).height(width / 2.8)
            .content_fit(iced::ContentFit::Contain);
        let build = companions::active(c);
        let name = stat(c, "name");
        let identity = details(&[s(c, "className"), companions::role(c), s(c, "server")]);
        let level = format!("Level {}   ·   Rapport {}", stat(c,"level"), stat(c,"rapport"));
        let title = if build.is_null() { "No active build".to_string() } else { stat(build,"name") };
        let weapon = companions::current_weapon(c);
        // Leave the middle clear for the healer's hand. Let long names and
        // enlarged text wrap freely below the art instead of clipping the stack.
        let lines = [&name, &identity, &level, &title, &weapon];
        if width < px(16) * 56. || name.chars().count() > 19 ||
            lines.iter().any(|v| v.chars().count() > 32 || v.contains('\n')) {
            return column![art, fallback].spacing(6).into();
        }
        let tag = if c["favorite"] == true { "FAVORITE COMPANION" } else { "COMPANION" };
        let mut stats = column![
            text(tag).size(px(13)).font(crate::typography::BUTTON).color(GOLD),
            text(name).size(px(30)).font(crate::typography::HEADING).color(INK),
        ].spacing(7);
        if !identity.is_empty() { stats = stats.push(text(identity).color(INK)); }
        stats = stats.push(text(level).color(INK))
            .push(text(title).font(crate::typography::BUTTON).size(px(19)).color(SAGE));
        if !weapon.is_empty() { stats = stats.push(text(weapon).color(INK)); }
        let panel = container(stats).padding(20).width(width * 0.41)
            .center_y(Fill).style(|_| container::Style {
                background: Some(Color::from_rgba(0.025, 0.05, 0.04, 0.72).into()),
                ..Default::default()
            });
        iced::widget::stack![art, panel].width(Fill).into()
    }

    pub(super) fn featured_profile(&self, companion: bool) -> Option<El<'static>> {
        if self.section_hidden(if companion { 6 } else { 5 }) { return None; }
        let data = &self.reference.data;
        let who = if companion { &self.companions.featured } else { &self.tasks.who };
        let c = featured(data, companion, who)?;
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
        let mut profile = card(row![badge, info].spacing(18).align_y(Alignment::Center));
        if companion {
            if let Some(handle) = self.companions.banners.get(c) {
                profile = self.illustrated_profile(c, handle, profile);
            }
            if self.store.native {
                profile = column![companion_picker(data, who), profile].spacing(10).into();
            }
        }
        Some(profile)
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
        assert_eq!(featured(&data, true, "a").unwrap()["id"], "a");
        assert_eq!(featured(&data, true, "gone").unwrap()["id"], "b");
        assert_eq!(featured(&data, false, "d").unwrap()["id"], "d");
        assert_eq!(featured(&data, false, "").unwrap()["id"], "c");
        assert!(featured(&Value::Null, true, "").is_none());
    }
}
