use super::*;
use crate::backup::Action::*;
use iced::widget::column;
use Msg::Backup as B;

impl App {
    pub(super) fn backups_panel(&self) -> El<'_> {
        let mut content = column![crate::typography::label("Backups and recovery")
            .size(crate::typography::px(22))
            .style(crate::appearance::paint(SAGE))]
        .spacing(12);
        if let Some(prompt) = &self.backups.prompt {
            use crate::backup::{Prompt, Secret};
            let creating = matches!(prompt, Prompt::Create);
            let field = |label: &'static str, value: &Secret, repeat: bool| {
                text_input(label, value.0.as_str())
                    .secure(true)
                    .padding(10)
                    .on_input(move |v| B(Enter(repeat, Secret(v.into()))))
            };
            content = content.push(
                crate::typography::label(if creating {
                    "Protect this backup"
                } else {
                    "Unlock backup"
                })
                .size(crate::typography::px(20)),
            );
            if let Prompt::Open(path) = prompt {
                content = content.push(crate::typography::label(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                ));
            }
            content = content
                .push("The password is never saved. A forgotten password cannot be recovered.")
                .push(field("Password", &self.backups.password, false));
            if creating {
                content=content.push(field("Confirm password",&self.backups.repeat,true)).push("Use at least 12 characters. Only this .eccbackup file is encrypted. Local saves and earlier backups stay unchanged.");
            }
            return card(
                content
                    .push(crate::typography::label(&self.backups.status).style(crate::appearance::paint(GOLD)))
                    .push(
                        row![
                            crate::keys::button(crate::typography::button_text("Cancel")).on_press(B(Cancel)),
                            crate::keys::button(crate::typography::button_text(if creating {
                                "Choose where to save"
                            } else {
                                "Unlock and review"
                            }))
                            .on_press(B(Submit))
                        ]
                        .spacing(12),
                    ),
            );
        }
        if self.backups.reviewing_history {
            return card(content.push(crate::typography::label("Clear local recovery history?").size(crate::typography::px(19)))
            .push("This permanently removes the previous workspace, the last import or reset snapshot, earlier note versions and the first notes recovery copy. You will lose those undo options.")
            .push("Current records, attachments, unsaved rescue files, external backups and original saves stay on disk.")
            .push(row![crate::keys::button(crate::typography::button_text("Cancel")).on_press(B(Cancel)),crate::keys::button(crate::typography::button_text("Clear recovery history")).style(button::danger).on_press(B(ClearHistory))].spacing(12)));
        }
        if self.backups.busy {
            return card(content.push(crate::typography::label(&self.backups.status)));
        }
        if let Some(p) = &self.backups.pending {
            let count = |k: &str| p.data[k].as_array().map(Vec::len).unwrap_or(0);
            let (title, confirm) = if p.undo {
                ("Undo the last import or reset?", "Restore snapshot")
            } else if p.reset {
                ("Reset the native workspace?", "Reset workspace")
            } else {
                ("Replace your native workspace?", "Import and replace")
            };
            content = content
                .push(crate::typography::label(title).size(crate::typography::px(21)))
                .push(crate::typography::label(&p.source).size(crate::typography::px(14)));
            if p.reset {
                content=content.push("This removes your characters, tasks, builds, test records, notes, research, achievements and economy history from the active workspace. Settings return to defaults. The original companion roster returns.")
            } else {
                content = content.push(crate::typography::label(format!(
                    "{} characters    •    {} tasks and goals    •    {} notes    •    {} tests",
                    count("characters"),
                    count("items"),
                    count("notes"),
                    count("playerTests") + count("companionTests")
                )))
            }
            if let Some(planner) = &p.planner {
                content = content.push(crate::typography::label(format!(
                    "My checklist will be replaced with {} saved entries.",
                    planner.tasks.len()
                )));
                if !p.undo {
                    content = content.push(crate::typography::label(format!(
                        "{} verified media files will be installed.",
                        p.media.len()
                    )))
                }
            } else if !p.media.is_empty() {
                content = content.push(crate::typography::label(format!(
                    "{} verified media files will be installed. My checklist stays unchanged.",
                    p.media.len()
                )));
            } else {
                content = content.push(
                    "My checklist stays unchanged. Attachments and inline pictures are excluded.",
                );
            }
            content=content.push(if p.undo{"Changes since the import or reset will be lost. This consumes the undo snapshot."}else if self.store.native{"Your current workspace and checklist will become the undo snapshot, replacing any earlier one."}else{"There is no active native workspace to snapshot. This action cannot be undone."});
            return card(
                content
                    .push("Recovery copies, existing media and your original save may remain on disk.")
                    .push(
                        row![
                            crate::keys::button(crate::typography::button_text("Cancel")).on_press(B(Cancel)),
                            crate::keys::button(crate::typography::button_text(confirm)).style(button::danger).on_press(B(Confirm))
                        ]
                        .spacing(12),
                    ),
            );
        }
        if !self.backups.status.is_empty() {
            content = content.push(crate::typography::label(&self.backups.status).style(crate::appearance::paint(GOLD)))
        }
        if self.store.native {
            let linked = crate::backup::linked_count(&self.reference.data);
            if linked > 0 {
                content=content.push(crate::typography::label(format!("{linked} current attachment links still use the original save folder. Copy them before deleting it. Older recovery copies may still need the originals.")).style(crate::appearance::paint(GOLD))).push(crate::keys::button(crate::typography::button_text("Copy attachments to native storage")).on_press(B(CopyLinked)));
            } else {
                content = content.push(
                    crate::typography::label("No current note or journal attachments point to an older save folder.")
                        .size(crate::typography::px(14)),
                );
            }
            let count = self.reference.rows("items").len();
            let size = self
                .store
                .path
                .metadata()
                .map(|x| x.len())
                .unwrap_or_default();
            if count >= 4500 || size >= 45 * 1024 * 1024 {
                content=content.push(crate::typography::label(format!("Near the backup limit — {count} of 5,000 tasks, {:.1} of 50 MiB. Copy the entire data folder before reducing an oversized workspace.",size as f64/1048576.)).style(crate::appearance::paint(GOLD)))
            }
            content = content
                .push("Back up your workspace, My checklist, current notes and drafts, pictures and linked files. Previous note versions stay on this device. New backups require a password. If you forget it, the backup cannot be recovered.")
                .push(crate::keys::button(crate::typography::button_text("Create Backup")).on_press(B(Protect)));
        }
        content = content
            .push(
                "Import a protected backup, ZIP or workspace JSON. Review the contents before replacing data.",
            )
            .push(
                row![
                    crate::keys::button(crate::typography::button_text("Import backup")).on_press(B(Import)),
                    crate::keys::button(crate::typography::button_text("Check storage"))
                        .style(button::secondary)
                        .on_press(B(Storage))
                ]
                .spacing(10),
            );
        if self.undo_path().is_file() {
            content = content.push(
                crate::keys::button(crate::typography::button_text("Undo last import or reset"))
                    .on_press(B(Undo)),
            )
        }
        if self.store.native {
            content = content.push(iced::widget::horizontal_rule(1)).push(
                row![
                    crate::keys::button(crate::typography::button_text("Clear recovery history…"))
                        .style(button::secondary)
                        .on_press(B(ReviewHistory)),
                    crate::keys::button(crate::typography::button_text("Reset workspace…"))
                        .style(button::secondary)
                        .on_press(B(Reset))
                ]
                .spacing(10),
            )
        }
        card(content)
    }
}
