use super::*;
use iced::widget::column;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Choice {
    AllCategories,
    Name(String),
    Create,
}
use Choice::*;
impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AllCategories => f.write_str("All categories"),
            Create => f.write_str("+ New category…"),
            Name(s) if s.is_empty() => f.write_str("Uncategorized"),
            Name(s) => f.write_str(s),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Location(pub String);
impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            f.write_str("No folder")
        } else {
            f.write_str(&self.0.replace('/', "  ›  "))
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Browse(pub Option<String>);
impl std::fmt::Display for Browse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => f.write_str("All folders"),
            Some(path) => write!(f, "{}", Location(path.clone())),
        }
    }
}
impl Editor {
    pub(super) fn categories(&self) -> Vec<Choice> {
        let mut set: BTreeSet<String> = [
            "Achievements",
            "Builds",
            "Companions",
            "Crafting",
            "Dungeons & Trials",
            "Economy",
            "Farming",
            "Gear & Sets",
            "General",
            "Housing",
            "PvP",
            "Quests",
            "Testing Journal",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        set.extend(self.book.notes.iter().map(|n| n.category.clone()));
        set.into_iter().map(Name).collect()
    }
    pub(super) fn locations(&self) -> Vec<Location> {
        std::iter::once(String::new())
            .chain(extra::folders(&self.book))
            .map(Location)
            .collect()
    }
    pub(super) fn included(&self, n: &Note) -> bool {
        self.extra
            .category
            .as_ref()
            .is_none_or(|s| s == &n.category)
            && self.extra.folder.as_ref().is_none_or(|s| {
                s == &n.folder
                    || (!s.is_empty()
                        && n.folder.strip_prefix(s).is_some_and(|v| v.starts_with('/')))
            })
    }
    pub(super) fn choose_category(&mut self, x: String) {
        if self.extra.category.is_some() {
            self.extra.category = Some(x.clone());
        }
        self.note_mut().category = x;
        self.change();
    }
    pub(super) fn organize_dialog(&self) -> Element<'_, Msg> {
        use extra::Action as A;
        let n = self.note();
        let title = if n.title.is_empty() {
            "Untitled"
        } else {
            &n.title
        };
        let mut body = column![
            text(match self.tool {
                3 => "Export note",
                6 => "Move note",
                _ => "New category",
            })
            .size(26),
            text(title).size(18).style(crate::appearance::paint(GOLD))
        ]
        .spacing(14);
        let action = |label: &'static str, m| {
            crate::keys::button(crate::typography::button_text(label))
                .padding([10, 16])
                .on_press(m)
        };
        let cancel = action("Cancel", Tools(0)).style(button::secondary);
        if self.tool == 3 {
            body = body.push("Choose a format, then choose where to save the file.");
            for (name, info, k) in [
                ("PDF", "Searchable text and inline pictures", 6),
                ("Markdown", "Formatted text for other editors", 3),
                ("Plain text", "Simple text without styling", 2),
                ("HTML", "A page you can open in a browser", 4),
            ] {
                body = body.push(
                    crate::keys::button(
                        row![
                            crate::typography::button_text(name).width(130),
                            text(info).size(15)
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding(12)
                    .width(Fill)
                    .style(button::secondary)
                    .on_press(Dialog(k)),
                );
            }
            body=body.push("PDF includes inline pictures. Separate attachments are excluded. Each job allows up to 100 pages, 100,000 characters and 5,000 lines.");
            if !self.f.range().is_empty() {
                body = body.push(action("Save selection as PDF", Dialog(7)));
            }
            body = body.push(row![
                action("Print…", Tools(15)),
                horizontal_space(),
                cancel
            ]);
        } else {
            let moving = self.tool == 6;
            let submit = Extra(if moving { A::Move } else { A::CreateCategory });
            if moving {
                body = body
                    .push(text(format!(
                        "Currently in  ·  {}",
                        Location(n.folder.clone())
                    )))
                    .push("Move to")
                    .push(
                        crate::keys::picker(
                            self.locations(),
                            Some(Location(self.extra.destination.clone())),
                            |v| Extra(A::Destination(v.0)),
                        )
                        .padding(10)
                        .width(Fill),
                    )
                    .push("Optional · Create a new folder here");
            }
            body = body.push(
                text_input(
                    if moving {
                        "New folder name"
                    } else {
                        "Category name"
                    },
                    &self.extra.input,
                )
                .padding(10)
                .on_input(|x| Extra(A::Input(x)))
                .on_submit(submit.clone()),
            );
            let creating = !self.extra.input.trim().is_empty();
            if moving {
                body=body.push(text(format!("Destination  ·  {}",Location(self.destination()))))
            .push(text("Choose No folder to remove the note from its folder. Empty folders disappear automatically.").size(14));
            }
            if !self.extra.warning.is_empty() {
                body = body.push(text(&self.extra.warning).style(crate::appearance::paint(GOLD)))
            }
            body = body.push(row![
                cancel,
                horizontal_space(),
                action(
                    if !moving {
                        "Create and apply"
                    } else if creating {
                        "Create and move"
                    } else {
                        "Move note"
                    },
                    submit
                )
            ]);
        }
        container(
            container(body)
                .padding(26)
                .max_width(620)
                .style(container::rounded_box),
        )
        .center(Fill)
        .into()
    }
    pub(super) fn destination(&self) -> String {
        let parent = &self.extra.destination;
        let child = self.extra.input.trim();
        if child.is_empty() {
            parent.clone()
        } else if parent.is_empty() {
            child.to_owned()
        } else {
            format!("{parent}/{child}")
        }
    }
}
