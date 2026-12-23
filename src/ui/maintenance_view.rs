use super::*;
use crate::maintenance::{Action::*, Screen};
use iced::widget::column;
use Msg::Maintenance as M;
fn action<'a>(label: &'static str, msg: maintenance::Action) -> crate::keys::KeyButton<'a, Msg> {
    crate::keys::button(crate::typography::button_text(label))
        .padding(10)
        .on_press(M(msg))
}
impl App {
    pub(super) fn maintenance_controls(&self) -> El<'_> {
        let mut c =
            column![crate::typography::label(&self.maintenance.status).style(appearance::paint(GOLD))].spacing(12);
        if self.store.native && !self.store.blocked {
            c=c.push(crate::typography::label("Unused attachments").size(crate::typography::px(21)))
                .push("Review unused note images and attachments from Notes and the Testing Journal. Current and recovery files stay protected.")
                .push(action("Scan for unused files",Scan).style(button::secondary));
        }
        card(
            c.push(iced::widget::horizontal_rule(1))
                .push(crate::typography::label("Danger Zone").size(crate::typography::px(22)))
                .push(
                    "Permanently remove this user’s local Command Center data from this computer.",
                )
                .push(action("Delete all application data", Begin).style(button::danger)),
        )
    }
    pub(super) fn maintenance_view(&self) -> El<'_> {
        let cancel = action("Cancel", Cancel).style(button::secondary);
        let c = column![
            crate::typography::label("Local storage").size(crate::typography::px(26)),
            crate::typography::label(&self.maintenance.status).style(appearance::paint(GOLD))
        ]
        .spacing(16);
        let c=match &self.maintenance.screen{
            Screen::Review(plan)=>{
                let mut buttons=row![cancel].spacing(12);
                if !plan.is_empty(){buttons=buttons.push(action("Remove unused files",Clean).style(button::danger))}
                c.push(crate::typography::label(format!("{} unused files · {} bytes",plan.len(),plan.values().sum::<u64>())))
                    .push("Only these unused media files will be removed. This cannot be undone.").push(buttons)
            }
            Screen::Phrase(s)=>{
                let mut next=crate::keys::button(crate::typography::button_text("Continue")).padding(10);
                if s=="DELETE"{next=next.on_press(M(Next))}
                c.push("Delete all application data?").push("This permanently deletes your workspace, checklist, settings, setup, notes, drafts, attachments, images, history and recovery copies. There is no undo. The application will close and show setup on next launch.")
                .push("The installed app, exported backups, documents and original import files stay on disk. This is ordinary deletion, not secure erasure.")
                .push("Type DELETE to continue.").push(text_input("DELETE",s).padding(10).on_input(|v|M(Type(v))))
                .push(row![cancel,next].spacing(12))
            }
            Screen::Confirm=>c.push("Permanently delete all local application data and close Command Center? You cannot undo this.")
                .push(row![cancel,action("Delete permanently and close",Delete).style(button::danger)].spacing(12)),
            Screen::Interrupted=>c.push("Deletion was interrupted. Some data may already be gone. Close the app or repeat confirmation to finish deletion. No data will be restored automatically.")
                .push(row![action("Close",Exit),action("Retry deletion…",Begin).style(button::danger)].spacing(12)),
            Screen::Stopped=>c.push("Storage is unavailable. Resolve the problem and reopen the application.").push(action("Close",Exit)),
            _=>c.push("Closing…"),
        };
        scrollable(container(card(c)).padding(32).max_width(780)).into()
    }
}
