use super::*;
use crate::privacy::{Action::*, Screen};
use iced::widget::column;
use Msg::Privacy as P;

const SCOPE: &str = "This password controls opening the app on this device. Local saves, attachments and recovery files remain unencrypted. Anyone with file access can read them. Backup passwords are separate.";
fn control<'a>(name: &'static str, action: privacy::Action) -> crate::keys::KeyButton<'a, Msg> {
    crate::keys::button(crate::typography::button_text(name)).padding(10).on_press(P(action))
}

impl App {
    pub(super) fn privacy_controls(&self) -> El<'_> {
        if !self.store.native || self.store.blocked {
            return column![].into();
        }
        let c = column![crate::typography::label("Privacy & Security").size(crate::typography::px(22)), crate::typography::label(SCOPE)].spacing(10);
        if self.privacy.enabled {
            card(c.push("Application password on").push(row![
                control("Change password", Change),
                control("Turn off password", Disable).style(button::secondary)
            ].spacing(10)))
        } else {
            card(c.push("Application password off").push(control("Set password", Set)))
        }
    }
    pub(super) fn privacy_view(&self) -> El<'_> {
        let state = &self.privacy;
        let mut c = column![crate::typography::label("ESO Command Center").size(crate::typography::px(26))].spacing(14);
        let field = |label: &'static str, value: &backup::Secret, action: fn(backup::Secret) -> privacy::Action| {
            text_input(label, value.0.as_str()).secure(true).padding(10)
                .on_input(move |v| P(action(backup::Secret(v.into()))))
        };
        if state.screen == Screen::Ask {
            c = c.push("Setup · Would you like to require a password to open ESO Command Center?")
                .push(SCOPE).push("You can change this later in Settings → Privacy & Security.")
                .push(control("No, continue without a password", Cancel))
                .push(control("Yes, set a password", Set).style(button::secondary));
        } else if state.screen == Screen::Blocked {
            c = c.push(crate::typography::label(&state.status)).push(control("Close", Exit));
        } else if state.screen == Screen::Unlock {
            c = c.push(field("Application password", &state.current, Current).on_submit(P(Submit)))
                .push(crate::typography::label(&state.status))
                .push(row![control("Close", Exit).style(button::secondary),control("Unlock", Submit)].spacing(10));
        } else {
            c = c.push(SCOPE);
            if state.enabled {
                c = c.push(field("Current password", &state.current, Current));
            }
            let label = if state.screen == Screen::Disable {
                "Turn off password"
            } else {
                c = c.push("Use at least 12 characters. Keep your password safe. Forgotten passwords cannot be recovered.")
                    .push(field("New application password", &state.new, New))
                    .push(field("Confirm new password", &state.repeat, Repeat));
                "Save password"
            };
            c = c.push(crate::typography::label(&state.status)).push(row![control("Cancel", Cancel).style(button::secondary),control(label, Submit)].spacing(10));
        }
        scrollable(container(card(c)).padding(32).max_width(740)).into()
    }
}
