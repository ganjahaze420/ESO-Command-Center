#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod keys;
mod achievements;
mod appearance;
mod placement;
mod backup;
mod characters;
mod player_art;
mod companions;
mod checklist;
mod routines;
mod crafting;
mod cycles;
mod dashboard;
mod dashboard_layout;
mod scenery;
mod pocket;
mod data;
mod economy;
mod journal;
mod maintenance;
mod notes;
mod offline;
#[cfg_attr(windows, path = "platform/windows.rs")]
#[cfg_attr(
    any(target_os = "linux", target_os = "macos"),
    path = "platform/unix.rs"
)]
mod platform;
mod player;
mod versions;
mod privacy;
#[cfg(test)]
mod render;
mod setup;
mod session;
mod adventures;
mod recovery;
mod sounds;
mod store;
mod tasks;
#[cfg(test)]
mod test_support;
mod typography;
mod ui;
use data::{Entry, Planner, Reference};
use iced::{widget::scrollable, window, Size, Task};
use std::path::PathBuf;
const ICON: &[u8] = include_bytes!("../assets/compass.png");
fn main() -> iced::Result {
    #[cfg(target_os = "linux")]
    offline::install().expect("Cannot enable offline mode");
    if std::env::args_os()
        .nth(1)
        .is_some_and(|x| x == "--offline-check")
    {
        offline::check().expect("Offline self-test failed");
        return Ok(());
    }
    let initial = App::default();
    if initial.reference.data["settings"]["hardwareAcceleration"] == false {
        std::env::set_var("ICED_BACKEND", "tiny-skia");
    }
    let logo = image::load_from_memory(ICON).expect("compass").into_rgba8();
    let icon = window::icon::from_rgba(logo.into_raw(), 128, 128).ok();
    let (size,position)=placement::initial(&initial);
    let app = iced::application("ESO Command Center", App::update, App::view);
    typography::FACES
        .into_iter()
        .fold(app, |app, face| app.font(face))
        .default_font(typography::BODY)
        .scale_factor(App::scale)
        .theme(|app: &App| app.scheme().theme())
        .subscription(|app: &App| {
            iced::Subscription::batch([
                if app.achievements.celebrating() {
                    iced::time::every(std::time::Duration::from_millis(40))
                        .map(|_| Msg::Achievement(achievements::Action::Frame))
                } else {
                    iced::Subscription::none()
                },
                window::close_requests().map(Msg::Close),
                if app.pocket.entering || app.pocket.restoring.is_some(){
                    if app.pocket.entering{iced::time::every(std::time::Duration::from_millis(180)).map(|_|Msg::Pocket(pocket::Action::Capture))}
                    else{iced::time::every(std::time::Duration::from_millis(190)).map(|_|Msg::Pocket(pocket::Action::Settle))}
                }else{iced::Subscription::none()},
                iced::time::every(std::time::Duration::from_secs(1))
                    .map(|_| Msg::Notes(notes::Msg::Tick)),
                iced::time::every(std::time::Duration::from_secs(30)).map(|_| Msg::Tick),
                iced::event::listen_with(|event, status, id| match event {
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Character(ref k),modifiers,..})
                        if ui::find::shortcut(k,modifiers)=>Some(Msg::Find(ui::find::Action::Open)),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Named(iced::keyboard::key::Named::F6),..})=>Some(Msg::Find(ui::find::Action::Navigate)),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),modifiers,..}) if status==iced::event::Status::Ignored=>Some(Msg::Tab(modifiers.shift())),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Character(ref k),modifiers,..})
                        if modifiers.control() && !modifiers.shift() && !modifiers.alt() && k.eq_ignore_ascii_case("q")=>Some(Msg::Quit),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),..})=>Some(Msg::ExitDecision(false)),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key: iced::keyboard::Key::Named(iced::keyboard::key::Named::F11),
                        ..
                    }) => Some(Msg::RestoreWindow(id)),
                    iced::Event::Window(
                        window::Event::Opened { size, .. } | window::Event::Resized(size),
                    ) => Some(Msg::Viewport(size)),
                    iced::Event::Window(window::Event::Moved(p))=>Some(Msg::Pocket(pocket::Action::Moved(p))),
                    iced::Event::Window(window::Event::FileDropped(path)) => Some(Msg::Notes(
                        notes::Msg::Extra(notes::extra::Action::Drop(path)),
                    )),
                    iced::Event::Window(window::Event::Focused) => Some(Msg::Tick),
                    _ => None,
                }),
                if app.finder.open {
                    iced::event::listen_with(|event,status,_|{
                        use iced::keyboard::{Event,Key,key::Named};
                        use ui::find::Action::*;
                        if let iced::Event::Keyboard(Event::KeyPressed{key:Key::Named(n), modifiers,..})=event {
                            return Some(Msg::Find(match n {
                                Named::ArrowDown=>Step(1), Named::ArrowUp=>Step(-1),
                                Named::Enter if status==iced::event::Status::Ignored=>Activate,
                                Named::F10 if modifiers.shift()=>Menu,
                                _=>return None
                            }))
                        }
                        None
                    })
                } else if app.editor.as_ref().is_some_and(|e| e.focused()) {
                    iced::event::listen_with(|event, _, _| match event {
                        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                            ..
                        }) => Some(Msg::Notes(notes::Msg::Extra(
                            notes::extra::Action::ExitFocus,
                        ))),
                        _ => None,
                    })
                } else if app.pocket.dragging.is_some(){
                    iced::event::listen_with(|ev,_,_|match ev{
                        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))=>Some(Msg::Pocket(pocket::Action::DropWidget(true))),
                        iced::Event::Mouse(iced::mouse::Event::CursorLeft)|iced::Event::Window(window::Event::Unfocused)|
                        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed{key:iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),..})=>Some(Msg::Pocket(pocket::Action::DropWidget(false))),_=>None
                    })
                } else if app.play.dragging.is_some(){
                    iced::event::listen_with(|ev,_,_|match ev{
                        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))=>Some(Msg::Session(session::Action::DropStep(true))),
                        iced::Event::Mouse(iced::mouse::Event::CursorLeft)|iced::Event::Window(window::Event::Unfocused)|
                        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed{key:iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),..})=>Some(Msg::Session(session::Action::DropStep(false))),_=>None
                    })
                } else if app.comp_drag.is_some() {
                    iced::event::listen_with(|event, status, _| match event {
                        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                            iced::mouse::Button::Left,
                        )) if status == iced::event::Status::Ignored => Some(Msg::CompEnd(None)),
                        iced::Event::Mouse(iced::mouse::Event::CursorLeft)
                        | iced::Event::Window(window::Event::Unfocused)
                        | iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                            ..
                        }) => Some(Msg::CompEnd(None)),
                        _ => None,
                    })
                } else if app.page == 0 && app.dashboard_customizing {
                    iced::event::listen_with(|event, status, _| match event {
                        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                            Some(Msg::DashboardPointerMoved(position))
                        }
                        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                            iced::mouse::Button::Left,
                        )) => Some(Msg::DashboardPointerReleased(
                            status == iced::event::Status::Ignored,
                        )),
                        iced::Event::Mouse(iced::mouse::Event::CursorLeft) => {
                            Some(Msg::DashboardResizeCancel)
                        }
                        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                            ..
                        }) => Some(Msg::DashboardDragCancel),
                        iced::Event::Window(window::Event::Unfocused) => {
                            Some(Msg::DashboardDragCancel)
                        }
                        _ => None,
                    })
                } else {
                    iced::Subscription::none()
                },
            ])
        })
        .window({
            let settings = window::Settings {
            size, position,
            min_size: Some(Size::new(360., 164.)),
            exit_on_close_request: false,
            icon,
            ..Default::default()
            };
            #[cfg(target_os = "linux")]
            let settings = {
                let mut linux = settings;
                linux.platform_specific.application_id = "eso-command-center-native".into();
                linux
            };
            settings
        })
        .run_with(move || {
            let mut app = initial;
            app.window_width=size.width;
            app.window_height=size.height;
            if !app.maintenance.active() && !app.privacy.active() {
                app.monitor(false);
                app.check_due();
            }
            (app, window::get_latest().and_then(|id| window::get_size(id).map(Msg::Viewport)))
        })
}
struct App {
    finder: ui::find::State,
    exit_prompt: Option<window::Id>,
    privacy: privacy::State,
    maintenance: maintenance::State,
    task_queries: [String; 3],
    pinned_done: [bool; 4],
    comp_drag: Option<usize>,
    comp_target: Option<usize>,
    backups: backup::State,
    prefs: Option<appearance::Draft>,
    achievements: achievements::State,
    crafting: crafting::State,
    economy: economy::State,
    play: session::State,
    adventures: adventures::State,
    recover:Option<(String,bool)>,
    journal: journal::State,
    editor: Option<notes::Editor>,
    tasks: tasks::State,
    versions: Option<versions::State>,
    player: player::State,
    player_art: player_art::State,
    window_width: f32,
    window_height: f32,
    checklist_title: Option<(usize,Entry)>,
    managing_tasks: bool,
    dashboard_customizing: bool,
    dashboard_reset_pending: bool,
    dashboard_dragging: Option<String>,
    dashboard_drop_target: Option<String>,
    dashboard_resize: Option<dashboard::Resize>,
    scenery: scenery::State,
    pocket:pocket::State,
    dashboard_cursor_x: f32,
    companions: companions::State,
    setup: Option<setup::Setup>,
    removal: Option<characters::Removal>,
    store: store::Store,
    form: Option<characters::Form>,
    confirm_restore: bool,
    reference: Reference,
    planner: Planner,
    reminder: Option<checklist::Clock>,
    task_note: Option<(usize, iced::widget::text_editor::Content)>,
    routines: routines::State,
    path: Option<PathBuf>,
    error: String,
    page: usize,
    query: String,
    draft: String,
    remove: Option<usize>,
    limit: usize,
    logo: iced::widget::image::Handle,
}
#[derive(Debug, Clone)]
enum Msg {
    Personal(usize, checklist::Action),
    Routine(routines::Action),
    Find(ui::find::Action),
    Tab(bool),
    ExitDecision(bool),
    Quit,
    Remember(window::Id,Size,Option<iced::Point>),
    Privacy(privacy::Action),
    Maintenance(maintenance::Action),
    PinnedView(usize, bool),
    CompStart(usize),
    CompEnter(usize),
    CompExit(usize),
    CompEnd(Option<usize>),
    Backup(backup::Action),
    Pref(appearance::Action),
    Achievement(achievements::Action),
    Craft(crafting::Action),
    Economy(economy::Action),
    ViewCompanionTest(usize),
    ArrangeWidgets,
    ActiveBuild(String),
    Session(session::Action),
    Adventure(adventures::Action),
    Recover(recovery::Action),
    OpenRecovery,
    Journal(journal::Action),
    Notes(notes::Msg),
    Close(window::Id),
    RestoreWindow(window::Id),
    Tracker(tasks::Action),
    KeepTask,
    DiscardTask,
    Tick,
    Version(versions::Action),
    Player(player::Action),
    PlayerArt(player_art::Action),
    WindowWidth(f32),
    Viewport(Size),
    ManageTasks, RenameTask(usize), TaskTitle(String), SaveTaskTitle, CancelTaskTitle,
    DashboardDragStart(String),
    DashboardDragHover(String),
    DashboardDragLeave(String),
    DashboardDragDrop(String),
    DashboardDragCancel,
    DashboardResizeStart(String),
    DashboardResizeCancel,
    Scene(scenery::Action),
    Pocket(pocket::Action),
    DashboardPointerMoved(iced::Point),
    DashboardPointerReleased(bool),
    Companion(companions::Action),
    Setup(setup::Action),
    RemoveCharacter(String),
    CancelRemoval,
    ConfirmRemoval,
    Restore(bool),
    ConfirmRestore,
    Edit(Option<String>),
    Field(usize, String),
    SaveCharacter,
    Cancel,
    Page(usize),
    Search(String),
    Draft(String),
    Add,
    Check(usize, bool),
    Remove(Option<usize>),
    Delete,
    More,
}
impl Default for App {
    fn default() -> Self {
        #[cfg(test)]
        let maintenance = maintenance::State::default();
        #[cfg(not(test))]
        let maintenance = data::location()
            .map_err(|e| e.to_string())
            .and_then(|p| {
                maintenance::State::start(p.parent().ok_or("Missing application directory")?)
            })
            .unwrap_or_else(maintenance::State::stopped);
        #[cfg(test)]
        let privacy = privacy::State::default();
        #[cfg(not(test))]
        let privacy = if maintenance.active() {
            privacy::State::default()
        } else {
            data::location().ok().and_then(|p| p.parent().map(privacy::State::start)).unwrap_or_default()
        };
        Self::load_session(maintenance, privacy)
    }
}
impl App {
    fn load_session(maintenance: maintenance::State, privacy: privacy::State) -> Self {
        let blocked = maintenance.active() || privacy.active();
        let recovery = if blocked {
            Some("Storage maintenance pending.".into())
        } else {
            data::location().ok().and_then(|p| backup::resume(&p).err())
        };
        let (planner, mut path, error) = if blocked {
            (Planner::default(), None, String::new())
        } else {
            match data::location().and_then(|p| Ok((Planner::load(&p)?, p))) {
                Ok((a, p)) => (a, Some(p), String::new()),
                Err(e) => (
                    Planner::default(),
                    None,
                    format!("Planner locked. Could not load local data ({e})."),
                ),
            }
        };
        let mut reference = Reference::load();
        let store_path = data::location()
            .map(|p| p.with_file_name("workspace-v1.json"))
            .unwrap_or_default();
        let mut store = if blocked {
            store::Store { path: store_path, native: false, blocked: true, notice: String::new() }
        } else {
            store::Store::open(store_path, &mut reference)
        };
        if let Some(e) = recovery {
            store.native = false;
            store.blocked = true;
            store.notice =
                format!("Import recovery failed. Restart after resolving the error. {e}");
            path = None;
        }
        App {
            finder: Default::default(),
            exit_prompt: None,
            privacy,
            maintenance,
            backups: Default::default(),
            editor: None,
            play: Default::default(),
            adventures: Default::default(),
            recover:None,
            journal: Default::default(),
            economy: Default::default(),
            crafting: Default::default(),
            achievements: Default::default(),
            prefs: None,
            tasks: tasks::State {
                who: reference.data["settings"]["nativeTaskCharacter"]
                    .as_str()
                    .filter(|id| reference.rows("characters").iter().any(|c| c["id"] == *id))
                    .unwrap_or_default()
                    .into(),
                ..Default::default()
            },
            versions: None,
            player: Default::default(),
            player_art: Default::default(),
            window_width: 1440.,
            window_height: 900.,
            checklist_title: None,
            managing_tasks: false,
            dashboard_customizing: false,
            task_queries: Default::default(),
            pinned_done: [false; 4],
            comp_drag: None,
            comp_target: None,
            dashboard_reset_pending: false,
            dashboard_dragging: None,
            dashboard_drop_target: None,
            dashboard_resize: None,
            scenery: Default::default(),
            pocket:Default::default(),
            dashboard_cursor_x: 0.0,
            companions: companions::State::default(),
            setup: store.needs_setup().then(setup::Setup::initial),
            removal: None,
            store,
            reference,
            form: None,
            confirm_restore: false,
            planner,
            task_note: None,
            reminder: None,
            routines: Default::default(),
            path,
            error,
            page: 0,
            query: String::new(),
            draft: String::new(),
            remove: None,
            limit: 50,
            logo: iced::widget::image::Handle::from_rgba(
                128,
                128,
                image::load_from_memory(ICON)
                    .unwrap()
                    .into_rgba8()
                    .into_raw(),
            ),
        }
    }
}
impl App {
    fn monitor(&mut self, baseline: bool) {
        if let Err(e) = self.cycle_check(chrono::Utc::now(), baseline) {
            self.store.notice = e
        }
    }
    fn update(&mut self, m: Msg) -> Task<Msg> {
        // Also accept size events while the workspace is locked or restoring.
        if let Msg::Viewport(size)=m {
            if size.width > 0. && size.height > 0. {
                if self.pocket.full.is_none() && (size.width<900. || size.height<660.) {
                    let normal=self.pocket.restoring.map(|(s,_)|s).unwrap_or(Size::new(size.width.max(900.),size.height.max(660.)));
                    return window::get_latest().and_then(move|id|window::resize(id,normal));
                }
                self.scenery.drag=None;
                self.window_width=size.width;
                self.window_height=size.height;
                self.dashboard_resize=None;
                self.dashboard_dragging=None;
                self.dashboard_drop_target=None;
                if let Some(ed)=self.editor.as_mut() {
                    if !ed.focused() && size.width < 1000. {ed.side=false;}
                }
            }
            return window::get_latest().and_then(window::get_maximized).map(|b|Msg::Scene(scenery::Action::Maximized(b)));
        }
        if let Msg::Tab(reverse)=m {
            return (if reverse {iced::widget::focus_previous()}else{iced::widget::focus_next()}).chain(keys::reveal())
        }
        if let Msg::Privacy(a) = m {
            return self.privacy_action(a);
        }
        if self.privacy.active() && !self.maintenance.active() {
            return if matches!(m, Msg::Close(_)) { iced::exit() } else { Task::none() };
        }
        if let Msg::Maintenance(a) = m {
            return self.maintain(a);
        }
        if self.maintenance.active() {
            return if matches!(m, Msg::Close(_)) {
                iced::exit()
            } else {
                Task::none()
            };
        }
        if let Msg::Remember(id,size,pos)=m {
            if self.exit_prompt.is_none() && self.store.native && !self.store.blocked {
                placement::remember(self,size,pos);
            }
            return window::close(id)
        }
        if let Some(id)=self.exit_prompt {
            match m {
                Msg::ExitDecision(true)=>{self.exit_prompt=None;return self.finish_exit(id)}
                Msg::ExitDecision(false)=>self.exit_prompt=None,
                _=>{}
            }
            return Task::none();
        }
        if matches!(m,Msg::Quit) {
            return window::get_latest().and_then(|id|Task::done(Msg::Close(id)));
        }
        if let Msg::RestoreWindow(id) = m {
            if self.editor.as_ref().is_some_and(|e| e.focused()) {
                return self.note_action(notes::Msg::Extra(notes::extra::Action::ExitFocus));
            }
            return window::change_mode(id, window::Mode::Windowed);
        }
        if let Msg::Backup(a) = m {
            return self.backup_update(a);
        }
        if self.backups.prompt.is_some()
            || self.backups.busy
            || self.backups.pending.is_some()
            || self.backups.reviewing_history
        {
            if !matches!(m, Msg::WindowWidth(_) | Msg::Close(_)) {
                return Task::none();
            }
        }
        if self.pocket.full.is_some() && self.checklist_title.is_some(){
            match m{
                Msg::Page(_)|Msg::Find(_)|Msg::RestoreWindow(_)|Msg::Close(_)=>{
                    self.error="Save or cancel the task before leaving.".into();
                    return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)
                }
                Msg::Pocket(ref a) if !matches!(a,pocket::Action::Moved(_)|pocket::Action::Settle)=>return Task::none(),
                _=>{}
            }
        }
        if self.pocket.full.is_some() && self.economy.form.is_some(){
            use economy::Action as EntryAction;
            match m{
                Msg::Close(id)=>return self.economy_update(EntryAction::Leave(None,Some(id))),
                Msg::Page(page)=>return self.economy_update(EntryAction::Leave(Some(page),None)),
                Msg::Find(_)|Msg::RestoreWindow(_)=>return Task::none(),
                Msg::Pocket(ref a) if !matches!(a,pocket::Action::Moved(_)|pocket::Action::Settle)=>return Task::none(),
                _=>{}
            }
        }
        if let Msg::Find(a)=m {return self.find_action(a)}
        if self.finder.open {
            match m {
                Msg::ExitDecision(false)=>return self.find_action(ui::find::Action::Close),
                Msg::Close(_)=>{self.finder=Default::default();}
                Msg::Notes(notes::Msg::Extra(notes::extra::Action::Drop(_)))=>return Task::none(),
                _=>{}
            }
        }
        if self.page==18 && self.adventures.viewer && matches!(m,Msg::ExitDecision(false)){
            self.adventures.viewer=false;
            return Task::none()
        }
        if self.page==18 && self.adventures.draft.is_some() && matches!(m,Msg::Page(_)|Msg::Close(_)){
            self.store.notice="Save or cancel your journal entry before leaving.".into();
            return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
        }
        if self.page==1 && self.checklist_title.is_some() && matches!(m,Msg::Page(_)|Msg::Close(_)) {
            self.error="Save or cancel the checklist changes before leaving.".into();
            return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
        }
        if self.page==14 && self.routines.draft.is_some() && matches!(m,Msg::Page(_)|Msg::Close(_)) {
            self.routines.warning="Save or cancel your routine edits before leaving.".into();
            return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
        }
        if self.pocket.full.is_some() && matches!(m,Msg::Find(_)|Msg::Page(_)|Msg::Close(_)|Msg::RestoreWindow(_)){
            let restore=self.pocket_update(pocket::Action::Full);
            return restore.chain(Task::done(m))
        }
        self.track(&m);
        match m {
            Msg::Pocket(a)=>return self.pocket_update(a),
            Msg::Scene(action)=>return self.scene_update(action),
            Msg::Version(action)=>return self.version_update(action),
            Msg::PinnedView(i, b) => {
                self.pinned_done[i] = b;
                return Task::none();
            }
            Msg::CompStart(i) => {
                self.comp_drag = Some(i);
                self.comp_target = None;
                return Task::none();
            }
            Msg::CompEnter(i) => {
                if self.comp_drag.is_some() {
                    self.comp_target = Some(i)
                }
                return Task::none();
            }
            Msg::CompExit(i) => {
                if self.comp_target == Some(i) {
                    self.comp_target = None
                }
                return Task::none();
            }
            Msg::CompEnd(target) => {
                self.comp_target = None;
                if let (Some(i), Some(j)) = (self.comp_drag.take(), target) {
                    if self.page == 6 && i != j {
                        return self.companion_update(companions::Action::Move(i, j));
                    }
                }
                return Task::none();
            }
            Msg::ArrangeWidgets if self.page == 13 && self.prefs.is_none() && self.store.native => {
                self.dashboard_customizing = true;
                self.dashboard_reset_pending = false;
                return self.navigate(Msg::Page(0));
            }
            Msg::ActiveBuild(id) if self.page == 0 && self.store.native => {
                let nav = self.update(Msg::Page(7));
                if self.page != 7 {
                    return nav;
                }
                return nav.chain(self.player_update(player::Action::View(id)));
            }
            Msg::ViewCompanionTest(i) if self.page == 6 && self.store.native => {
                let nav = self.update(Msg::Page(15));
                if self.page != 15 {
                    return nav;
                }
                return nav.chain(self.journal_update(journal::Action::Open(true, i)));
            }
            Msg::Page(_) | Msg::Close(_) | Msg::Tracker(tasks::Action::Cancel)
                if matches!(self.page, 2 | 3 | 4 | 11)
                    && self.tasks.draft.is_some()
                    && self.tasks.draft != self.tasks.original =>
            {
                self.tasks.leave = Some(Box::new(m));
                return scrollable::snap_to(
                    scrollable::Id::new("main"),
                    scrollable::RelativeOffset::START,
                );
            }
            Msg::KeepTask => {
                self.tasks.leave = None;
                return Task::none();
            }
            Msg::DiscardTask => {
                if let Some(next) = self.tasks.leave.take() {
                    self.tasks.draft = None;
                    self.tasks.original = None;
                    if let Msg::Close(id)=*next {return self.finish_exit(id);}
                    return self.update(*next);
                }
                return Task::none();
            }
            Msg::Pref(a) => return self.preference_update(a),
            Msg::Page(i) if self.prefs.is_some() => {
                return if i == 13 {
                    Task::none()
                } else {
                    self.preference_update(appearance::Action::Leave(Some(i), None))
                }
            }
            Msg::Close(id) if self.prefs.is_some() => {
                return self.preference_update(appearance::Action::Leave(None, Some(id)))
            }
            Msg::Page(_)
            | Msg::Close(_)
            | Msg::Player(player::Action::Cancel | player::Action::List)
                if self.page == 7 && self.player.page == player::Page::Editor =>
            {
                self.player.leave = Some(Box::new(m));
                return scrollable::snap_to(
                    scrollable::Id::new("main"),
                    scrollable::RelativeOffset::START,
                );
            }
            Msg::Player(player::Action::Discard) => {
                if let Some(next) = self.player.leave.take() {
                    if matches!(*next, Msg::Player(_)) {
                        return self.player_update(player::Action::Cancel);
                    }
                    self.player = Default::default();
                    if let Msg::Close(id)=*next {return self.finish_exit(id);}
                    return self.update(*next);
                }
                return Task::none();
            }
            Msg::Player(player::Action::Keep) => {
                self.player.leave = None;
                return Task::none();
            }
            Msg::Achievement(a) => return self.achievement_update(a),
            Msg::Page(i) if self.page == 10 && self.achievements.editing() => {
                return self.achievement_update(achievements::Action::Leave(Some(i), None))
            }
            Msg::Close(id) if self.page == 10 && self.achievements.editing() => {
                return self.achievement_update(achievements::Action::Leave(None, Some(id)))
            }
            Msg::Craft(a) => return self.craft_update(a),
            Msg::Page(i) if self.page == 9 && self.crafting.editing() => {
                return self.craft_update(crafting::Action::Leave(Some(i), None))
            }
            Msg::Close(id) if self.page == 9 && self.crafting.editing() => {
                return self.craft_update(crafting::Action::Leave(None, Some(id)))
            }
            Msg::Economy(a) => return self.economy_update(a),
            Msg::Page(i) if self.page == 11 && self.economy.form.is_some() => {
                return self.economy_update(economy::Action::Leave(Some(i), None))
            }
            Msg::Close(id) if self.page == 11 && self.economy.form.is_some() => {
                return self.economy_update(economy::Action::Leave(None, Some(id)))
            }
            Msg::Session(a) => return self.session_update(a),
            Msg::OpenRecovery if self.page==13=>{
                self.finder.group=Some(9);
                self.expire_records();
                return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)
            }
            Msg::Recover(a)=>{
                self.store.notice.clear();
                if let Err(e)=self.recover_row(a){self.store.notice=e}
                return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)
            }
            Msg::Adventure(a) => return self.adventure_update(a),
            Msg::Journal(a) => return self.journal_update(a),
            Msg::Page(_) | Msg::Close(_) if matches!(self.page,8|15) && self.journal.editing() => {
                return self.journal_update(journal::Action::Leave(
                    match m {
                        Msg::Page(i) => Some(i),
                        _ => None,
                    },
                    match m {
                        Msg::Close(id) => Some(id),
                        _ => None,
                    },
                ))
            }
            Msg::Close(id) => {
                self.checkpoint_session();
                if self.save_notes() {
                    if self.reference.data["settings"]["confirmExit"] == true {
                        self.exit_prompt=Some(id);
                        return Task::none();
                    }
                    return self.finish_exit(id);
                }
                return Task::none();
            }
            Msg::Notes(notes::Msg::WorkspaceSearch) => return self.find_action(ui::find::Action::Open),
            Msg::Notes(notes::Msg::Home) => return self.update(Msg::Page(0)),
            Msg::Notes(action) => return self.note_action(action),
            Msg::Page(i) if self.editor.is_some() => {
                if i == 12 || !self.save_notes() {
                    return Task::none();
                }
                self.editor = None;
            }
            _ => {}
        }
        match &m {
            Msg::DashboardPointerMoved(p) => {
                self.scene_move(*p);
                let x=&p.x;
                self.dashboard_cursor_x = *x;

                if let Some(resize) = &mut self.dashboard_resize {
                    resize.preview = dashboard::resize_preview(
                        resize.original,
                        *x - resize.start_x,
                        resize.step,
                        resize.columns,
                    );
                }

                return Task::none();
            }

            Msg::DashboardResizeStart(key) => {
                if self.store.native
                    && self.page == 0
                    && self.dashboard_customizing
                    && dashboard::valid(key)
                {
                    self.dashboard_dragging = None;
                    self.dashboard_drop_target = None;

                    let (columns, unit) = dashboard::grid(self.window_width);

                    let original = dashboard::size(&self.reference.data["settings"], key);

                    self.dashboard_resize = Some(dashboard::Resize {
                        key: key.clone(),
                        start_x: self.dashboard_cursor_x,
                        original,
                        preview: original,
                        step: unit + 14.0,
                        columns,
                    });
                }

                return Task::none();
            }

            Msg::DashboardResizeCancel => {
                self.scenery.drag=None;
                self.dashboard_resize = None;
                return Task::none();
            }

            Msg::DashboardPointerReleased(ignored) => {
                self.scene_release();
                if let Some(resize) = self.dashboard_resize.take() {
                    if self.store.native
                        && self.page == 0
                        && self.dashboard_customizing
                        && resize.preview != resize.original
                    {
                        let mut next = self.reference.data.clone();

                        next["settings"]["nativeWidgetSizes"][&resize.key] =
                            serde_json::json!(resize.preview);

                        if let Err(e) = self.store.write_workspace(&mut self.reference, next, false)
                        {
                            self.store.notice = e;
                        }
                    }
                } else if *ignored {
                    self.dashboard_dragging = None;
                    self.dashboard_drop_target = None;
                }

                return Task::none();
            }

            Msg::DashboardDragStart(key) => {
                self.dashboard_resize = None;
                if self.store.native
                    && self.page == 0
                    && self.dashboard_customizing
                    && dashboard::valid(key)
                {
                    self.dashboard_dragging = Some(key.clone());
                    self.dashboard_drop_target = None;
                }
                return Task::none();
            }

            Msg::DashboardDragHover(key) => {
                if let Some(source) = &self.dashboard_dragging {
                    self.dashboard_drop_target = if source != key {
                        Some(key.clone())
                    } else {
                        None
                    };
                }
                return Task::none();
            }

            Msg::DashboardDragLeave(key) => {
                if self.dashboard_drop_target.as_ref() == Some(key) {
                    self.dashboard_drop_target = None;
                }
                return Task::none();
            }

            Msg::DashboardDragDrop(target) => {
                let source = self.dashboard_dragging.take();
                self.dashboard_drop_target = None;

                if self.store.native && self.page == 0 && self.dashboard_customizing {
                    if let Some(source) = source {
                        if source != *target {
                            let mut next = self.reference.data.clone();

                            let mut order = dashboard::order(&next["settings"]);

                            if dashboard::reposition(&mut order, &source, target) {
                                next["settings"]["nativeWidgetOrder"] = serde_json::json!(order);

                                if let Err(e) =
                                    self.store.write_workspace(&mut self.reference, next, false)
                                {
                                    self.store.notice = e;
                                }
                            }
                        }
                    }
                }
                return Task::none();
            }

            Msg::DashboardDragCancel => {
                self.scenery.drag=None;
                self.dashboard_resize = None;
                self.dashboard_dragging = None;
                self.dashboard_drop_target = None;
                return Task::none();
            }

            Msg::Page(_) | Msg::WindowWidth(_) => {
                self.dashboard_resize = None;
                self.dashboard_dragging = None;
                self.dashboard_drop_target = None;
            }

            Msg::Tracker(_) => {
                self.dashboard_resize = None;
                self.dashboard_dragging = None;
                self.dashboard_drop_target = None;
            }

            _ => {}
        }

        if let Msg::Routine(a) = m {
            return self.routine_update(a);
        }
        if let Msg::Tick = m {
            self.checkpoint_session();
            self.check_due();
            if self.setup.is_none() && !self.confirm_restore && self.removal.is_none() {
                self.expire_records();
                self.monitor(false)
            }
            return Task::none();
        }
        if let Msg::Tracker(action) = m {
            self.monitor(false);
            return self.task_update(action);
        }

        if let Msg::WindowWidth(width) = m {
            self.window_width = width;
            return Task::none();
        }
        if let Msg::PlayerArt(a) = m {
            if let Err(e)=self.player_art_update(a){self.store.notice=e}
            return Task::none()
        }
        if let Msg::Player(a) = m {
            return self.player_update(a);
        }
        if let Msg::Companion(a) = m {
            return self.companion_update(a);
        }

        if let Msg::Setup(action) = m {
            let snap = matches!(
                action,
                setup::Action::Open
                    | setup::Action::Next
                    | setup::Action::Back
                    | setup::Action::Finish
                    | setup::Action::Close
            );
            self.store.notice.clear();
            let finished = matches!(action, setup::Action::Finish);
            let first = !self.store.native;
            if let Err(e) = self.setup_action(action) {
                self.store.notice = e
            } else if finished && self.setup.is_none() {
                if first { self.privacy.offer(); }
                self.monitor(false)
            }
            if snap || !self.store.notice.is_empty() {
                return scrollable::snap_to(
                    scrollable::Id::new("main"),
                    scrollable::RelativeOffset::START,
                );
            }
            return Task::none();
        }
        let result = match &m {
        Msg::RemoveCharacter(id) if self.store.native=>{
          self.store.notice.clear();
          match characters::removal(&self.reference.data,id){
          Ok(r)=>self.removal=Some(r),Err(e)=>self.store.notice=e}
          return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)
        },
        Msg::CancelRemoval=>{self.removal=None;self.store.notice.clear();Ok(())},
        Msg::ConfirmRemoval => self.removal.take()
            .ok_or_else(|| "No character selected.".to_owned())
            .and_then(|r| self.store.commit(&mut self.reference, r.next))
            .map(|_| {
                if !self.reference.rows("characters").iter().any(|c| c["id"] == self.tasks.who) {
                    self.tasks.who.clear();
                }
                self.query.clear();
                self.store.notice = "Character removed. Restore the previous copy in Settings before making another save to undo.".into();
            }),
            Msg::Restore(b) => {
                self.tasks.reset=None;self.confirm_restore = *b;
                Ok(())
            }
            Msg::ConfirmRestore if self.confirm_restore => {
                self.confirm_restore = false;
                self.form = None;
                self.store.restore(&mut self.reference).map(|_| {self.finder=Default::default();self.companions=companions::State::default();self.player=Default::default();self.tasks=Default::default();self.monitor(true)})
            }
            Msg::Edit(id) if self.store.native => {
                self.form = characters::Form::new(&self.reference.data, id.clone());
                self.store.notice.clear();
                return scrollable::snap_to(
                    scrollable::Id::new("main"),
                    scrollable::RelativeOffset::START,
                );
            }
            Msg::Field(i, v) => {
                if let Some(f) = &mut self.form {
                    f.values[*i] = v.clone()
                }
                return Task::none();
            }
            Msg::Cancel => {
                self.form = None;
                self.store.notice.clear();
                Ok(())
            }
            Msg::SaveCharacter => self
                .form
                .as_ref()
                .ok_or("No character selected.".to_string())
                .and_then(|f| f.apply(&self.reference.data))
                .and_then(|v| self.store.commit(&mut self.reference, v))
                .map(|_| {
                    self.store.notice = "Character saved in the native workspace.".into();
                    self.form = None;
                    self.query.clear()
                }),
            _ => return self.navigate(m),
        };
        if let Err(e) = result {
            self.store.notice = e
        }
        Task::none()
    }
    fn navigate(&mut self, m: Msg) -> Task<Msg> {
        let mut next = self.planner.clone();
        match m {
            Msg::Page(i) => {
                self.recover=None;
                self.adventures.viewer=false;
                self.adventures.managing=false;
                self.player_art.draft=None;
                self.scenery.drag=None;
                self.scenery.editor=None;self.play.dragging=None;self.play.focus=false;
                self.scenery.reset=false;
                self.versions=None;
                self.managing_tasks=false;
                if i==14 && self.store.native {
                    self.companions.photos=companions::State::load(&self.reference.data).photos;
                }
                self.routines.confirm=false;
                self.finder.group=None;
                self.comp_drag = None;
                self.comp_target = None;
                if (2..=4).contains(&self.page) {
                    self.task_queries[self.page - 2] = std::mem::take(&mut self.tasks.q);
                }
                let filter = &self.reference.data["settings"]["nativeTaskFilters"][i.to_string()];
                let who = std::mem::take(&mut self.tasks.who);
                self.tasks = tasks::State {
                    who,
                    q: if (2..=4).contains(&i) {
                        self.task_queries[i - 2].clone()
                    } else {
                        String::new()
                    },
                    status: filter.as_str().unwrap_or_default().to_owned(),
                    archive: i == 4 && filter == true,
                    collapsed: std::mem::take(&mut self.tasks.collapsed),
                    hide_checklist: self.tasks.hide_checklist,
                    ..Default::default()
                };
                if self.player.page != player::Page::Editor {
                    self.player = Default::default();
                }
                self.confirm_restore = false;
                if !self.store.blocked {
                    self.store.notice.clear()
                }
                self.removal = None;
                if i == 6 && self.store.native {
                    if !matches!(
                        self.companions.screen,
                        companions::Screen::Build | companions::Screen::Identity
                    ) {
                        let featured = std::mem::take(&mut self.companions.featured);
                        self.companions = companions::State::load(&self.reference.data);
                        self.companions.featured = featured;
                    }
                }
                if i == 12 && self.store.native {
                    match notes::Editor::workspace(
                        &self.reference.data,
                        self.store.path.with_file_name("notes-v1"),
                    ) {
                        Ok(mut ed) => {
                            ed.side = self.window_width >= 1000.;
                            self.editor = Some(ed)
                        }
                        Err(e) => self.store.notice = format!("Notes could not open safely. {e}"),
                    }
                }
                if matches!(i,8|15) && self.journal.companion_list != (i==15) {
                    self.journal.switch_list(i==15);
                }
                if !matches!(i,8|15) {
                    self.journal.reset_detail()
                }
                if i != 9 {
                    self.crafting.delete = None;
                    self.crafting.error.clear();
                }
                if i != 10 {
                    self.achievements.close()
                }
                self.page = i;
                self.query.clear();
                self.remove = None;
                self.limit = 50;
                return scrollable::snap_to(
                    scrollable::Id::new("main"),
                    scrollable::RelativeOffset::START,
                );
            }
            Msg::Search(s) => {
                self.query = s;
                self.limit = 50;
                return Task::none();
            }
            Msg::More => {
                self.limit += 50;
                return Task::none();
            }
            Msg::ManageTasks => { self.managing_tasks = !self.managing_tasks; self.remove=None; return Task::none(); }
            Msg::RenameTask(i) => {
                if i<=next.tasks.len() {
                    let entry=next.tasks.get(i).cloned().unwrap_or_else(||Entry{expanded:true,..Default::default()});
                    self.checklist_title=Some((i,entry.clone()));
                    self.remove=None;
                    self.reminder=None;
                    self.task_note=Some((i,iced::widget::text_editor::Content::with_text(&entry.notes)));
                }
                return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START);
            }
            Msg::TaskTitle(title) => {
                if let Some((_,draft))=&mut self.checklist_title {draft.title=title;}
                return Task::none();
            }
            Msg::CancelTaskTitle => {self.checklist_title=None; self.task_note=None; self.reminder=None; self.error.clear(); return Task::none();}
            Msg::SaveTaskTitle => {
                let Some((i,draft))=&self.checklist_title else {return Task::none()};
                if draft.title.trim().is_empty() || *i>next.tasks.len() {return Task::none();}
                if self.reminder.is_some() {
                    self.error="Schedule or cancel the reminder before saving.".into();
                    return Task::none();
                }
                let mut edited=draft.clone();
                edited.title=edited.title.trim().to_owned();
                if *i==next.tasks.len() {next.tasks.push(edited);} else {
                    if edited.due==next.tasks[*i].due {edited.notified=next.tasks[*i].notified;}
                    next.tasks[*i]=edited;
                }
            }
            Msg::Draft(s) => {
                self.draft = s;
                return Task::none();
            }
            Msg::Remove(i) => {
                self.remove = i;
                if self.pocket.full.is_some(){return scrollable::snap_to(scrollable::Id::new("main"),scrollable::RelativeOffset::START)}
                return Task::none();
            }
            Msg::Add if !self.draft.trim().is_empty() => next.tasks.push(Entry {
                title: self.draft.trim().into(),
                done: false,
            ..Entry::default()
            }),
            Msg::Personal(i, ref a) if self.checklist_title.as_ref().is_some_and(|(j,_)| i==*j) => {
                if let Some((j,mut draft))=self.checklist_title.take() {
                    self.personal_change(i,&mut draft,a);
                    self.checklist_title=Some((j,draft));
                }
                return Task::none();
            }
            Msg::Personal(i, ref a) if i < next.tasks.len() => {
                if !self.personal_change(i, &mut next.tasks[i], a) { return Task::none(); }
            }
            Msg::Check(i, v) if i < next.tasks.len() => {
                next.tasks[i].done = v;
                for step in &mut next.tasks[i].steps { step.done = v; }
            }
            Msg::Delete => {
                if let Some(i) = self.remove.filter(|i| *i < next.tasks.len()) {
                    self.task_note = None;
                    self.reminder = None;
                    let entry=next.tasks.remove(i);
                    next.deleted.insert(0,(recovery::now(),i,entry));
                } else {
                    return Task::none();
                }
            }
            _ => return Task::none(),
        }
        if let Some(p) = &self.path {
            match next.save_checked(p, &self.planner) {
                Ok(()) => {
                    if next.tasks.len() > self.planner.tasks.len() {
                        if self.pocket.full.is_some(){self.pocket.completed[5]=false;}
                        self.draft.clear()
                    }
                    if let Msg::Check(i, done) = m {
                        if self.planner.tasks[i].done != done {
                            sounds::notify(
                                &self.reference.data,
                                if done {
                                    sounds::Cue::Task
                                } else {
                                    sounds::Cue::Undo
                                },
                            )
                        }
                    }
                    if matches!(m,Msg::SaveTaskTitle|Msg::Delete) {self.checklist_title=None; self.task_note=None; self.reminder=None;}
                    self.planner = next;
                    self.remove = None;
                    self.error.clear()
                }
                Err(e) => self.error = format!("Change could not be saved ({e})."),
            }
        }
        Task::none()
    }
}
