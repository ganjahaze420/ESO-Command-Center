// Local UI lock. No credential enters the workspace, backup or log.
use crate::{backup::Secret, data, platform, store::{atomic, Result}, App, Msg};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};
use iced::Task;
use std::{fs, path::Path};

pub const FILE: &str = "app-lock-v1.phc";
const DAMAGED: &str = "Cannot read the application lock. Restore the original lock file and restart.";
const WRONG: &str = "Incorrect application password.";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Screen {
    #[default]
    Off,
    Ask,
    Unlock,
    Enable,
    Change,
    Disable,
    Blocked,
}
#[derive(Clone, Debug)]
pub enum Action {
    Set,
    Change,
    Disable,
    Current(Secret),
    New(Secret),
    Repeat(Secret),
    Submit,
    Cancel,
    Exit,
}
#[derive(Default)]
pub struct State {
    pub screen: Screen,
    pub enabled: bool,
    pub current: Secret,
    pub new: Secret,
    pub repeat: Secret,
    pub status: String,
}
fn read(root: &Path) -> Result<Option<String>> {
    let path = root.join(FILE);
    if platform::is_link(root) || platform::is_link(&path) {
        return Err(DAMAGED.into());
    }
    if !path.try_exists().map_err(|_| DAMAGED)? {
        return Ok(None);
    }
    let hash = String::from_utf8(data::bounded(&path, 256).map_err(|_| DAMAGED)?)
        .map_err(|_| DAMAGED)?;
    // Only process the parameters emitted by this version. Bound the work
    // before asking the password-hash library to inspect a local file.
    let tail = hash.strip_prefix("$argon2id$v=19$m=65536,t=3,p=1$").ok_or(DAMAGED)?;
    let (salt, output) = tail.split_once('$').ok_or(DAMAGED)?;
    if salt.len() != 22 || output.len() != 43 || PasswordHash::new(&hash).is_err() {
        return Err(DAMAGED.into());
    }
    Ok(Some(hash))
}
fn verify(root: &Path, password: &str) -> Result<()> {
    let encoded = read(root)?.ok_or(DAMAGED)?;
    if password.is_empty() || password.len() > 1024 {
        return Err(WRONG.into());
    }
    let parsed = PasswordHash::new(&encoded).map_err(|_| DAMAGED)?;
    Argon2::default().verify_password(password.as_bytes(), &parsed).map_err(|_| WRONG.into())
}
fn update(root: &Path, state: &State) -> Result<()> {
    if state.screen == Screen::Enable {
        if read(root)?.is_some() {
            return Err("Application lock changed. Restart first.".into());
        }
    } else if matches!(state.screen, Screen::Change | Screen::Disable) {
        verify(root, state.current.0.as_str())?;
    } else {
        return Err("No password change requested.".into());
    }
    let path = root.join(FILE);
    if state.screen == Screen::Disable {
        return fs::remove_file(path).map_err(|e| e.to_string());
    }
    let password = state.new.0.as_str();
    if password.trim().chars().count() < 12 || password.len() > 1024 {
        return Err("Use at least 12 characters and no more than 1,024 bytes.".into());
    }
    if password != state.repeat.0.as_str() {
        return Err("Passwords do not match.".into());
    }
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|_| "Cannot generate a password salt.")?;
    let salt = SaltString::encode_b64(&salt).map_err(|e| e.to_string())?;
    let params = Params::new(65536, 3, 1, Some(32)).map_err(|e| e.to_string())?;
    let encoded = Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password(password.as_bytes(), &salt).map_err(|e| e.to_string())?.to_string();
    atomic(&path, encoded.as_bytes())
}
impl State {
    pub fn start(root: &Path) -> Self {
        match read(root) {
            Ok(None) => Self::default(),
            Ok(Some(_)) => Self { screen: Screen::Unlock, enabled: true, ..Self::default() },
            Err(status) => Self { screen: Screen::Blocked, status, ..Self::default() },
        }
    }
    pub fn active(&self) -> bool {
        self.screen != Screen::Off
    }
    pub fn offer(&mut self) {
        if !self.enabled && !self.active() {
            self.screen = Screen::Ask;
        }
    }
}
impl App {
    pub fn privacy_action(&mut self, action: Action) -> Task<Msg> {
        use Action::*;
        let screen = self.privacy.screen;
        if self.maintenance.active() || (screen == Screen::Off &&
            (self.page != 13 || !self.store.native || self.store.blocked ||
             self.prefs.is_some() || self.setup.is_some() || self.backups.busy ||
             self.backups.prompt.is_some() || self.backups.pending.is_some() ||
             self.backups.reviewing_history)) {
            return Task::none();
        }
        let editing = matches!(screen, Screen::Enable | Screen::Change | Screen::Disable);
        let enabled = self.privacy.enabled;
        match action {
            Exit if matches!(screen, Screen::Unlock | Screen::Blocked) => return iced::exit(),
            Cancel if editing || screen == Screen::Ask => {
                self.privacy = privacy_idle(enabled);
            }
            Set if !enabled && matches!(screen, Screen::Ask | Screen::Off) => {
                self.privacy.screen = Screen::Enable;
            }
            Change if enabled && screen == Screen::Off => self.privacy.screen = Screen::Change,
            Disable if enabled && screen == Screen::Off => self.privacy.screen = Screen::Disable,
            Current(v) if enabled && (editing || screen == Screen::Unlock) => self.privacy.current = v,
            New(v) if editing => self.privacy.new = v,
            Repeat(v) if editing => self.privacy.repeat = v,
            Submit if screen == Screen::Unlock => {
                let path = self.store.path.clone();
                let result = path.parent().ok_or_else(|| DAMAGED.to_string())
                    .and_then(|root| verify(root, self.privacy.current.0.as_str()));
                if let Err(e) = result {
                    self.privacy.current = Secret::default();
                    self.privacy.status = e;
                } else {
                    let width = self.window_width;
                    let session = std::mem::take(&mut self.maintenance);
                    *self = Self::load_session(session, privacy_idle(true));
                    self.window_width = width;
                    self.monitor(false);
                    self.check_due();
                }
            }
            Submit if editing => {
                let state = &self.privacy;
                match self.maintenance.exclusive(&self.store, |root| update(root, state)) {
                    Ok(()) => {
                        self.privacy = privacy_idle(screen != Screen::Disable);
                        self.store.notice = "Application password settings saved.".into();
                    }
                    Err(e) => self.privacy.status = e,
                }
            }
            _ => {}
        }
        Task::none()
    }
}
fn privacy_idle(enabled: bool) -> State {
    State { enabled, ..State::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn secret(value: &str) -> Secret {
        Secret(value.to_string().into())
    }
    #[test]
    fn opt_in_change_and_disable() {
        let dir = crate::test_support::temp_dir("ecc-privacy");
        let first = "test phrase first";
        let second = "test phrase second";
        let mut state = State::start(&dir);
        assert_eq!(state.screen, Screen::Off);
        state.offer();
        assert_eq!(state.screen, Screen::Ask);
        state.screen = Screen::Enable;
        state.new = secret(first);
        assert!(update(&dir, &state).is_err());
        assert!(!dir.join(FILE).exists());
        state.repeat = secret(first);
        update(&dir, &state).unwrap();
        assert_eq!(State::start(&dir).screen, Screen::Unlock);
        let original = fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(!original.contains(first));
        let mut locked = App::load_session(Default::default(), State::start(&dir));
        locked.store.path = dir.join("workspace-v1.json");
        assert!(locked.path.is_none() && !locked.store.native);
        let _ = locked.view();
        for msg in [Msg::Page(13), Msg::Privacy(Action::Cancel),
                    Msg::Privacy(Action::Current(secret("wrong"))), Msg::Privacy(Action::Submit)] {
            let _ = locked.update(msg);
        }
        assert_eq!(locked.page, 0);
        assert_eq!(locked.privacy.screen, Screen::Unlock);
        assert!(locked.privacy.current.0.is_empty());
        state.screen = Screen::Change;
        state.new = secret(second);
        state.repeat = secret(second);
        state.current = secret("wrong");
        assert!(update(&dir, &state).is_err());
        assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), original);
        state.current = secret(first);
        update(&dir, &state).unwrap();
        assert!(verify(&dir, first).is_err());
        state.screen = Screen::Disable;
        assert!(update(&dir, &state).is_err());
        state.current = secret(second);
        update(&dir, &state).unwrap();
        assert_eq!(State::start(&dir).screen, Screen::Off);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn damaged_lock_fails_closed_and_setup_defaults_off() {
        let dir = crate::test_support::temp_dir("ecc-lock");
        fs::write(dir.join(FILE), b"invalid").unwrap();
        assert_eq!(State::start(&dir).screen, Screen::Blocked);
        let mut app = App::default();
        app.privacy.offer();
        let _ = app.view();
        let _ = app.update(Msg::Privacy(Action::Cancel));
        assert!(!app.privacy.enabled && !app.privacy.active());
        let mut existing = privacy_idle(true);
        existing.offer();
        assert!(existing.enabled && !existing.active());
        fs::remove_dir_all(dir).unwrap();
    }
}
