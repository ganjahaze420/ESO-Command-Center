use super::*;

use crate::{App, Msg};
use iced::Task;
#[derive(Clone, Debug)]
pub enum Action {
    Protect,
    Unlock(std::path::PathBuf),
    Enter(bool, Secret),
    Submit,
    CopyLinked,
    ReviewHistory,
    ClearHistory,
    Reset,
    Export(Secret),
    Import,
    Undo,
    Storage,
    Ready(std::result::Result<Option<Arc<Prepared>>, String>),
    Report(String),
    Cancel,
    Confirm,
}
#[derive(Clone, Default)]
pub struct Secret(pub zeroize::Zeroizing<String>);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[private]")
    }
}
pub enum Prompt {
    Create,
    Open(std::path::PathBuf),
}
#[derive(Default)]
pub struct State {
    pub prompt: Option<Prompt>,
    pub password: Secret,
    pub repeat: Secret,
    pub reviewing_history: bool,
    pub pending: Option<Arc<Prepared>>,
    pub busy: bool,
    pub status: String,
}
impl App {
    pub fn undo_path(&self) -> PathBuf {
        self.store.path.with_file_name(UNDO)
    }
    pub fn backup_update(&mut self, a: Action) -> Task<Msg> {
        use Action::*;
        let welcome = self.setup.as_ref().is_some_and(|w| w.step == 0) && !self.store.native;
        if !welcome && (self.page != 13 || self.setup.is_some() || self.prefs.is_some()) {
            return Task::none();
        }
        if self.backups.busy && !matches!(a, Ready(_) | Report(_) | Unlock(_)) {
            return Task::none();
        }
        if self.backups.pending.is_some() && !matches!(a, Cancel | Confirm) {
            return Task::none();
        }
        let root = self.store.path.parent().unwrap_or(Path::new("")).to_owned();
        let report = |s| Msg::Backup(Report(s));
        if self.backups.reviewing_history && !matches!(a, Cancel | ClearHistory) {
            return Task::none();
        }
        let a = if self.backups.prompt.is_some() {
            match a {
                Enter(repeat, secret) => {
                    if repeat {
                        self.backups.repeat = secret
                    } else {
                        self.backups.password = secret
                    }
                    self.backups.status.clear();
                    return Task::none();
                }
                Cancel => Cancel,
                Submit => {
                    let pass = &self.backups.password.0;
                    let creating = matches!(self.backups.prompt, Some(Prompt::Create));
                    if pass.len() > 1024
                        || pass.is_empty()
                        || (creating && pass.trim().chars().count() < 12)
                    {
                        self.backups.status =
                            "Use at least 12 characters and at most 1,024 bytes.".into();
                        return Task::none();
                    }
                    if creating && pass != &self.backups.repeat.0 {
                        self.backups.status = "Passwords do not match.".into();
                        return Task::none();
                    }
                    self.backups.repeat = Secret::default();
                    let pass = std::mem::take(&mut self.backups.password);
                    if let Some(Prompt::Open(path)) = self.backups.prompt.take() {
                        self.backups.busy = true;
                        self.backups.status = "Unlocking and checking backup…".into();
                        return Task::perform(
                            async move {
                                prepare_inner(&path, false, Some(pass.0.as_str()))
                                    .map(|v| Some(Arc::new(v)))
                            },
                            |r| Msg::Backup(Ready(r)),
                        );
                    }
                    Export(pass)
                }
                _ => return Task::none(),
            }
        } else {
            a
        };
        match a {
            Enter(..) | Submit => return Task::none(),
            Protect if self.store.native && !self.store.blocked => {
                self.backups.prompt = Some(Prompt::Create);
                self.backups.status.clear();
            }
            Protect => return Task::none(),
            Unlock(p) => {
                self.backups.busy = false;
                self.backups.status.clear();
                self.backups.prompt = Some(Prompt::Open(p));
            }
            CopyLinked => {
                if !self.store.native || self.store.blocked {
                    return Task::none();
                }
                self.backups.status=match copy_linked(&mut self.store,&mut self.reference,|p|crate::data::bounded(p,25*MB).map_err(err)){
                    Ok(n)=>format!("Copied and verified {n} attachments. Originals are unchanged. Create a new protected backup for safekeeping."),
                    Err(e)=>format!("Copy stopped. Keep the original folder. {e}")
                };
            }
            ReviewHistory if self.store.native => {
                self.backups.reviewing_history = true;
                self.backups.status.clear();
            }
            ClearHistory if self.backups.reviewing_history && self.store.native => {
                self.backups.reviewing_history = false;
                self.backups.status = match clear_history(&self.store, &mut self.reference) {
                    Ok(()) => {
                        "Cleared local recovery history. Current notes and media are unchanged."
                            .into()
                    }
                    Err(e) => format!("Cleanup stopped. Some copies may remain. {e}"),
                }
            }
            ReviewHistory | ClearHistory => return Task::none(),
            Reset => {
                if self.store.native {
                    self.backups.pending = Some(Arc::new(Prepared {
                        data: crate::setup::fresh(),
                        planner: None,
                        media: Files::new(),
                        undo: false,
                        reset: true,
                        source: "Fresh native workspace".into(),
                    }));
                }
            }
            Report(s) => {
                self.backups.busy = false;
                self.backups.status = s;
            }
            Ready(r) => {
                self.backups.busy = false;
                self.backups.status.clear();
                match r {
                    Ok(p) => self.backups.pending = p,
                    Err(e) => self.backups.status = format!("Import stopped. {e}"),
                }
            }
            Cancel => {
                self.backups = State::default();
            }
            Confirm => {
                if let Some(p) = self.backups.pending.take() {
                    match install(&self.store, &self.reference.data, &self.planner, &p) {
                        Ok(()) => {
                            let width = self.window_width;
                            *self = App::default();
                            self.window_width = width;
                            if welcome { self.privacy.offer(); }
                            self.page = if welcome { 0 } else { 13 };
                            self.backups.status=if p.reset{"Workspace reset. Use Undo last import or reset to recover your records."}else if p.undo{"Previous workspace and checklist restored."}else{"Import complete. Open the Dashboard to review your data."}.into();
                        }
                        Err(e) => {
                            self.backups.status = format!("Import stopped. {e}");
                            if root.join(PENDING).exists() {
                                self.store.blocked = true;
                                self.store.native = false;
                                self.path = None;
                                self.store.notice =
                                    "Restart to complete recovery before editing.".into();
                            }
                        }
                    }
                }
            }
            Storage => {
                self.backups.busy = true;
                self.backups.status = "Measuring storage…".into();
                return Task::perform(
                    async move {
                        match usage(&root){Ok((b,n))=>format!("Native folder including recovery files    •    {:.2} MiB    •    {n} files",b as f64/MB as f64),Err(e)=>e}
                    },
                    report,
                );
            }
            Export(pass) => {
                let ext = "eccbackup";
                if !self.store.native || self.store.blocked {
                    return Task::none();
                }
                if self.path.is_none() {
                    self.backups.status =
                        "Resolve the locked checklist before exporting a full backup.".into();
                    return Task::none();
                }
                let data = self.reference.data.clone();
                let planner = self.planner.clone();
                self.backups.busy = true;
                self.backups.status = "Choose a new file for your backup…".into();
                return Task::perform(
                    async move {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .set_file_name(format!(
                                "ESO-Native-{}.{}",
                                chrono::Utc::now().format("%Y%m%d-%H%M%S"),
                                ext
                            ))
                            .add_filter("Backup", &[ext])
                            .save_file()
                            .await
                        else {
                            return String::new();
                        };
                        let mut path = file.path().to_owned();
                        if path.extension().is_none() {
                            path.set_extension(ext);
                        }
                        if !path
                            .extension()
                            .is_some_and(|s| s.eq_ignore_ascii_case(ext))
                        {
                            return format!("Choose a .{ext} filename.");
                        }
                        if !outside_workspace(&root, &path) {
                            return "Choose an existing folder outside the native workspace."
                                .into();
                        }
                        match export_full(&root, &path, data, Some(&planner), Some(pass.0.as_str()))
                        {
                            Ok(()) => format!("Saved {}", path.display()),
                            Err(e) => format!("Backup stopped. {e}"),
                        }
                    },
                    report,
                );
            }
            Import | Undo => {
                self.backups.busy = true;
                self.backups.status = "Checking backup…".into();
                let undo = matches!(a, Undo);
                let previous = self.undo_path();
                return Task::perform(
                    async move {
                        let p = if undo {
                            previous
                        } else {
                            let Some(f) = rfd::AsyncFileDialog::new()
                                .add_filter(
                                    "Backup or workspace JSON",
                                    &["zip", "eccbackup", "bin", "json"],
                                )
                                .pick_file()
                                .await
                            else {
                                return Ready(Ok(None));
                            };
                            f.path().to_owned()
                        };
                        if !undo {
                            match needs_password(&p) {
                                Ok(true) => return Unlock(p),
                                Ok(false) => {}
                                Err(e) => return Ready(Err(e)),
                            }
                        }
                        Ready(prepare(&p, undo).map(|p| Some(Arc::new(p))))
                    },
                    Msg::Backup,
                );
            }
        }
        iced::widget::scrollable::snap_to(
            iced::widget::scrollable::Id::new("main"),
            iced::widget::scrollable::RelativeOffset::START,
        )
    }
}
