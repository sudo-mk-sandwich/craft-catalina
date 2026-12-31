#![forbid(unsafe_code)]
//! Craftalina: a small window around install.sh. It checks what is needed, installs missing parts
//! on a click, builds the chosen app and offers to copy it to Applications and to clean up.
//! (Unofficial community tool, not affiliated with the authors of the apps.)

mod backend;
mod bootstrap;
mod i18n;
mod logview;
mod menu;
mod model;
mod settings;
mod spinner;
mod steps;
mod themeicon;
mod updates;

use backend::{parse_marker, Event, PidHandle, TaskKind};
use model::{format_duration, format_size, format_took, Busy, BuildState, ResultState, Status};
use eframe::egui::{self, Align, Color32, Layout, RichText, Shape, Stroke};
use settings::Theme;
use i18n::{app_description, installed_status, t, Lang, K};
use std::collections::HashMap;

const ISSUES_URL: &str = "https://github.com/sudo-mk-sandwich/craft-catalina/issues";
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const GREEN: Color32 = Color32::from_rgb(46, 160, 67);
const RED: Color32 = Color32::from_rgb(207, 34, 46);
const ORANGE: Color32 = Color32::from_rgb(219, 135, 0);

#[derive(Clone, PartialEq, Debug)]
enum Check {
    Unknown,
    Ok(String),
    Missing,
    Low(String),
    Other,
}

impl Check {
    fn is_ok(&self) -> bool {
        matches!(self, Check::Ok(_))
    }
}

struct Prereqs {
    tools: Check,
    rust: Check,
    target: Check,
    disk: Check,
    arch: Check,
    macos: String,
}

struct AppEntry {
    name: String,
    descr: String,
}

#[derive(Clone, Copy)]
enum Icon {
    Ok,
    Bad,
    Warn,
    Busy,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Select,
    Building,
    Done,
    Failed,
}

/// Seconds between the end of the build and the sleep (time to cancel it).
const SLEEP_COUNTDOWN_SECS: u64 = 60;

struct Builder {
    screen: Screen,
    build: Option<BuildState>,
    result: Option<ResultState>,
    show_log: bool,
    /// When the log was last copied with a button or the context menu (for the short "copied" note).
    copied_at: Option<Instant>,
    /// Section 1 (requirements) is unfolded. Folded when everything was fine the last time.
    reqs_open: bool,
    /// The user folded or unfolded section 1 by hand in this session: do not move it on its own then.
    reqs_user: bool,
    /// Display filters of the app list (only this session).
    cancelled_notice: bool,
    lang: Lang,
    script: Option<PathBuf>,
    preparing: bool,
    prep_rx: Receiver<Option<PathBuf>>,
    /// Set while the newest build script is fetched before a build; says whether that worked.
    refresh_rx: Option<Receiver<bool>>,
    /// The app that was selected while the list is loaded again.
    reselect: Option<String>,
    ctx: egui::Context,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    prereqs: Prereqs,
    apps: Vec<AppEntry>,
    /// app name -> installed version (from install.sh --installed)
    installed: HashMap<String, String>,
    log_menu: logview::LogMenu,
    /// app name -> newest stable version on GitHub, when known
    latest: HashMap<String, String>,
    latest_rx: Receiver<(String, Option<String>)>,
    /// Apps whose newest version was already asked for (or is being asked for) in this session.
    lookup_queued: std::collections::HashSet<String>,
    /// Queue of the workers that ask GitHub (several at once).
    lookup_tx: Sender<String>,
    settings: settings::Settings,
    next_dir: Option<PathBuf>,
    folder_rx: Receiver<Option<String>>,
    folder_tx: Sender<Option<String>>,
    selected: Option<usize>,
    checking: bool,
    tools_wait: bool,
    rust_busy: bool,
    last_line: String,
    next_poll: Option<Instant>,
    /// Put the Mac to sleep after a successful build (not saved: it starts unchecked every time).
    sleep_after: bool,
    /// When the countdown before the sleep ends.
    sleep_deadline: Option<Instant>,
    /// The question "quit and stop the build?" is shown.
    confirm_close: bool,
    /// The question was answered with yes: the next close request goes through.
    allow_close: bool,
    /// The question "really cancel the build?" is shown.
    confirm_cancel: bool,
    /// The Dock icon shows a badge for a finished build.
    badge_shown: bool,
    /// Cmd+Q from the menu bar (macOS).
    quit_rx: Option<Receiver<()>>,
}

impl Builder {
    fn new(ctx: &egui::Context) -> Self {
        // Everything one point larger than egui's default.
        ctx.all_styles_mut(|style| {
            for font in style.text_styles.values_mut() {
                font.size += 1.0;
            }
        });
        let (tx, rx) = channel();
        let (prep_tx, prep_rx) = channel();
        let (latest_tx, latest_rx) = channel();
        let lookup_tx = updates::start_workers(latest_tx.clone(), ctx.clone());
        let (folder_tx, folder_rx) = channel();
        let settings_loaded = settings::load();
        let reqs_ok_before = settings_loaded.reqs_ok;
        ctx.set_theme(theme_preference(settings_loaded.theme));
        {
            // Getting the newest install.sh can take a moment (download), so it runs on a thread.
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = prep_tx.send(bootstrap::prepare());
                ctx.request_repaint();
            });
        }
        let b = Builder {
            screen: Screen::Select,
            build: None,
            result: None,
            show_log: false,
            copied_at: None,
            reqs_open: !reqs_ok_before,
            reqs_user: false,
            cancelled_notice: false,
            sleep_after: false,
            sleep_deadline: None,
            confirm_close: false,
            allow_close: false,
            confirm_cancel: false,
            badge_shown: false,
            quit_rx: None,
            lang: Lang::detect(),
            script: None,
            preparing: true,
            prep_rx,
            refresh_rx: None,
            reselect: None,
            ctx: ctx.clone(),
            tx,
            rx,
            prereqs: Prereqs {
                tools: Check::Unknown,
                rust: Check::Unknown,
                target: Check::Unknown,
                disk: Check::Unknown,
                arch: Check::Unknown,
                macos: String::new(),
            },
            apps: Vec::new(),
            installed: HashMap::new(),
            log_menu: logview::LogMenu::default(),
            // The versions seen last time are shown at once; the lookup refreshes them.
            latest: updates::read_all_cache(),
            latest_rx,
            lookup_queued: std::collections::HashSet::new(),
            lookup_tx,
            settings: settings_loaded,
            next_dir: settings::next_to_app(),
            folder_rx,
            folder_tx,
            selected: None,
            checking: false,
            tools_wait: false,
            rust_busy: false,
            last_line: String::new(),
            next_poll: None,
        };
        b
    }

    /// Called when the script is known: loads the app list and checks the requirements.
    fn script_ready(&mut self, script: Option<PathBuf>) {
        self.preparing = false;
        self.script = script;
        if self.script.is_none() {
            return;
        }
        self.start(TaskKind::ListApps, &["--list-apps"]);
        self.refresh_installed();
        self.start_check();
        // For tests only: start a build without clicking.
        if let Ok(app) = std::env::var("CRAFTALINA_AUTOSTART") {
            self.start_build(&app);
        }
    }

    /// Looks again at which apps are installed. When that is known, the newest versions are asked
    /// for in the background (only for installed apps, and answers are kept for an hour).
    fn refresh_installed(&mut self) {
        self.installed.clear();
        self.start(TaskKind::Installed, &["--installed"]);
    }

    /// Asks for the newest version of one app in the background (once per app and session).
    fn queue_lookup(&mut self, name: &str, version: &str) {
        if version == "?" || self.lookup_queued.contains(name) {
            return;
        }
        self.lookup_queued.insert(name.to_string());
        let _ = self.lookup_tx.send(name.to_string());
    }

    /// Safety net when the list of installed apps is complete: anything not asked yet is asked now.
    fn start_latest_lookup(&mut self) {
        let todo: Vec<(String, String)> = self.installed.iter().map(|(n, v)| (n.clone(), v.clone())).collect();
        for (n, v) in todo {
            self.queue_lookup(&n, &v);
        }
    }

    fn update_available(&self, app: &str) -> bool {
        match (self.installed.get(app), self.latest.get(app)) {
            (Some(i), Some(n)) => updates::is_newer(i, n),
            _ => false,
        }
    }

    fn handle_installed_line(&mut self, rest: &str) {
        // Fields: name, version, path (the path may contain spaces).
        let mut f = rest.splitn(3, ' ');
        let name = f.next().unwrap_or("");
        let version = f.next().unwrap_or("?");
        if !name.is_empty() {
            // The first line is the one in the chosen folder: it wins over a copy elsewhere.
            self.installed.entry(name.to_string()).or_insert_with(|| version.to_string());
            // Do not wait for the rest of the list: ask for this app's newest version right now.
            self.queue_lookup(name, version);
        }
    }

    /// The folder chosen for the apps (CRAFT_INSTALL_DIR), or None for the Applications folder.
    fn install_dir(&self) -> Option<String> {
        self.settings
            .install_dir(self.next_dir.as_deref())
            .filter(|d| std::path::Path::new(d).is_dir())
    }

    /// True when a folder was chosen that is gone (deleted, drive not connected).
    fn install_dir_missing(&self) -> bool {
        self.settings
            .install_dir(self.next_dir.as_deref())
            .map(|d| !std::path::Path::new(&d).is_dir())
            .unwrap_or(false)
    }

    fn set_location(&mut self, location: settings::Location) {
        if self.settings.location != location {
            self.settings.location = location;
            settings::save(&self.settings);
            self.refresh_installed();
        }
    }

    fn choose_folder(&self) {
        let tx = self.folder_tx.clone();
        let ctx = self.ctx.clone();
        let prompt = t(self.lang, K::LocPrompt).to_string();
        std::thread::spawn(move || {
            let _ = tx.send(settings::choose_folder(&prompt));
            ctx.request_repaint();
        });
    }

    fn location_row(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        let current = match self.settings.location {
            settings::Location::Applications => t(l, K::LocApplications).to_string(),
            settings::Location::NextToApp => t(l, K::LocNextTo).to_string(),
            settings::Location::Custom => settings::pretty(&self.settings.custom),
        };
        let mut pick: Option<settings::Location> = None;
        let mut choose = false;
        ui.horizontal(|ui| {
            ui.label(t(l, K::InstallLocation));
            egui::ComboBox::from_id_salt("install-location")
                .width(300.0)
                .truncate()
                .selected_text(current)
                .show_ui(ui, |ui| {
                    let cur = self.settings.location;
                    if ui.selectable_label(cur == settings::Location::Applications, t(l, K::LocApplications)).clicked() {
                        pick = Some(settings::Location::Applications);
                    }
                    if let Some(dir) = &self.next_dir {
                        let text = format!("{} ({})", t(l, K::LocNextTo), settings::pretty(&dir.to_string_lossy()));
                        if ui.selectable_label(cur == settings::Location::NextToApp, text).clicked() {
                            pick = Some(settings::Location::NextToApp);
                        }
                    }
                    if ui.selectable_label(false, t(l, K::LocChoose)).clicked() {
                        choose = true;
                    }
                });
        });
        if self.install_dir_missing() {
            ui.colored_label(ORANGE, t(l, K::LocMissing));
        }
        if let Some(p) = pick {
            // A chosen "next to Craftalina" that does not exist cannot happen; Custom needs a folder.
            self.set_location(p);
        }
        if choose {
            self.choose_folder();
        }
    }

    fn start(&self, kind: TaskKind, args: &[&str]) -> Option<PidHandle> {
        self.start_awake(kind, args, false)
    }

    /// What the script is told through the environment: where the apps live and how to build.
    fn child_env(&self) -> Vec<(&'static str, Option<String>)> {
        let flag = |on: bool| Some(if on { "1" } else { "0" }.to_string());
        vec![
            ("CRAFT_INSTALL_DIR", self.install_dir()),
            ("CRAFT_DMG", flag(self.settings.dmg)),
            ("CRAFT_SKIP_CLI", flag(self.settings.skip_cli)),
            ("CRAFT_PRIORITY", Some(self.settings.priority.env_value().to_string())),
        ]
    }

    fn start_awake(&self, kind: TaskKind, args: &[&str], keep_awake: bool) -> Option<PidHandle> {
        let script = self.script.as_ref()?;
        let ctx = self.ctx.clone();
        Some(backend::spawn(script.clone(), kind, args, keep_awake, self.child_env(), self.tx.clone(), move || {
            ctx.request_repaint()
        }))
    }

    fn start_build(&mut self, app: &str) {
        let mut state = BuildState::new(app);
        match bootstrap::refreshable() {
            // First the newest install.sh and patches, then the build (see poll_refresh).
            Some(dest) => {
                state.apply_line(&format!("@@STEP {}", steps::FETCHING_SCRIPT));
                let (tx, rx) = channel();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(bootstrap::refresh(&dest));
                    ctx.request_repaint();
                });
                self.refresh_rx = Some(rx);
            }
            None => state.pid = self.start_awake(TaskKind::Build, &["--machine", "--build", app], true),
        }
        self.build = Some(state);
        self.result = None;
        self.show_log = false;
        self.cancelled_notice = false;
        self.screen = Screen::Building;
    }

    /// Starts the build once the newest build script is there (or could not be fetched).
    fn poll_refresh(&mut self) {
        let Some(fresh) = self.refresh_rx.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.refresh_rx = None;
        // The first start may have used the copy inside the app; from now on the downloaded one.
        if fresh {
            if let Some(dest) = bootstrap::refreshable() {
                self.script = Some(dest.join("install.sh"));
            }
        }
        let Some(app) = self.build.as_ref().map(|b| b.app.clone()) else { return };
        let pid = self.start_awake(TaskKind::Build, &["--machine", "--build", &app], true);
        if let Some(b) = self.build.as_mut() {
            if !fresh {
                if let Some(step) = b.steps.first_mut() {
                    *step = steps::FETCH_FAILED.to_string();
                }
            }
            b.pid = pid;
        }
        if fresh {
            // The new script may know more apps.
            self.reselect = self.selected.and_then(|i| self.apps.get(i)).map(|a| a.name.clone());
            self.selected = None;
            self.apps.clear();
            self.start(TaskKind::ListApps, &["--list-apps"]);
        }
    }

    fn pause_build(&mut self) {
        if let Some(b) = self.build.as_mut() {
            if b.can_pause() {
                if let Some(pid) = &b.pid {
                    backend::pause(pid);
                }
                b.pause();
            }
        }
    }

    fn resume_build(&mut self) {
        if let Some(b) = self.build.as_mut() {
            if b.paused {
                if let Some(pid) = &b.pid {
                    backend::resume(pid);
                }
                b.resume();
            }
        }
    }

    fn build_running(&self) -> bool {
        self.build.as_ref().is_some_and(|b| b.status == Status::Running)
    }

    /// Makes the Dock icon jump once when the window is in the background (macOS ignores the request
    /// when the app is the active one anyway).
    fn bounce_dock(&mut self, badge: &str) {
        let focused = self.ctx.input(|i| i.viewport().focused);
        if focused != Some(true) {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
            menu::dock_badge(Some(badge));
            self.badge_shown = true;
        }
    }

    fn cancel_build(&mut self) {
        if let Some(b) = self.build.as_mut() {
            if b.status == Status::Running && !b.cancel_requested {
                b.cancel_requested = true;
                if let Some(pid) = &b.pid {
                    backend::terminate(pid);
                }
            }
        }
        // Cancelled while the build script was still being fetched: nothing runs yet.
        if self.refresh_rx.take().is_some() {
            self.build_finished();
        }
    }



    /// Every requirement is met (a low disk counts as not met).
    fn prereqs_ok(&self) -> bool {
        let p = &self.prereqs;
        p.tools.is_ok() && p.rust.is_ok() && p.target.is_ok() && p.disk.is_ok() && p.arch.is_ok()
    }

    fn start_check(&mut self) {
        if self.checking {
            return;
        }
        self.checking = true;
        self.start(TaskKind::Check, &["--check"]);
    }

    fn handle_check_line(&mut self, rest: &str) {
        let mut parts = rest.splitn(3, ' ');
        let what = parts.next().unwrap_or("");
        let status = parts.next().unwrap_or("");
        let detail = parts.next().unwrap_or("").trim().to_string();
        let value = match (what, status) {
            ("macos", _) => {
                self.prereqs.macos = status.to_string();
                return;
            }
            (_, "ok") | ("arch", "intel") => Check::Ok(detail),
            (_, "missing") => Check::Missing,
            ("disk", "low") => Check::Low(detail),
            ("arch", "other") => Check::Other,
            _ => Check::Unknown,
        };
        match what {
            "tools" => self.prereqs.tools = value,
            "rust" => self.prereqs.rust = value,
            "target" => self.prereqs.target = value,
            "disk" => self.prereqs.disk = value,
            "arch" => self.prereqs.arch = value,
            _ => {}
        }
    }

    fn handle_app_line(&mut self, rest: &str) {
        // Fields: name, tested (0 or 1, not shown in the window), description.
        let mut f = rest.splitn(3, '\t');
        let name = f.next().unwrap_or("").to_string();
        let _tested = f.next();
        let descr = f.next().unwrap_or("").to_string();
        if !name.is_empty() {
            self.apps.push(AppEntry { name, descr });
        }
    }

    fn drain_events(&mut self) {
        while let Ok(answer) = self.folder_rx.try_recv() {
            if let Some(dir) = answer {
                self.settings.custom = dir;
                self.settings.location = settings::Location::Custom;
                settings::save(&self.settings);
                self.refresh_installed();
            }
        }
        while let Ok((name, found)) = self.latest_rx.try_recv() {
            if let Some(v) = found {
                self.latest.insert(name, v);
            }
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Line(kind, line) => {
                    let marker = parse_marker(&line);
                    match (kind, marker) {
                        (TaskKind::Check, Some(("CHECK", rest))) => self.handle_check_line(rest),
                        (TaskKind::ListApps, Some(("APP", rest))) => self.handle_app_line(rest),
                        (TaskKind::Installed, Some(("INSTALLED_APP", rest))) => self.handle_installed_line(rest),
                        (TaskKind::InstallRust, Some(("STEP", rest))) => self.last_line = rest.to_string(),
                        (TaskKind::InstallRust, None) if !line.trim().is_empty() => {
                            self.last_line = line.trim().to_string()
                        }
                        (TaskKind::InstallRust, Some(("ERROR", rest))) => self.last_line = rest.to_string(),
                        (TaskKind::Build, _) => {
                            if let Some(b) = self.build.as_mut() {
                                b.apply_line(&line);
                            }
                        }
                        (TaskKind::Info | TaskKind::Copy | TaskKind::Clean, _) => {
                            if let Some(r) = self.result.as_mut() {
                                r.apply_line(&line);
                            }
                        }
                        _ => {}
                    }
                }
                Event::Done(kind, _code) => match kind {
                    TaskKind::Check => {
                        self.checking = false;
                        if self.prereqs.tools.is_ok() {
                            self.tools_wait = false;
                        }
                        // Everything fine: remember it (next start the section stays folded) and fold it,
                        // unless the user opened it. Something missing: show the section.
                        let ok = self.prereqs_ok();
                        if self.settings.reqs_ok != ok {
                            self.settings.reqs_ok = ok;
                            settings::save(&self.settings);
                        }
                        if ok {
                            if !self.reqs_user {
                                self.reqs_open = false;
                            }
                        } else {
                            self.reqs_open = true;
                        }
                    }
                    TaskKind::InstallRust => {
                        self.rust_busy = false;
                        self.start_check();
                    }
                    TaskKind::InstallTools => {
                        self.next_poll = Some(Instant::now() + Duration::from_secs(4));
                    }
                    TaskKind::ListApps => {
                        if let Some(name) = self.reselect.take() {
                            self.selected = self.apps.iter().position(|a| a.name == name);
                        }
                    }
                    TaskKind::Installed => self.start_latest_lookup(),
                    TaskKind::Build => self.build_finished(),
                    TaskKind::Info => {}
                    TaskKind::Copy | TaskKind::Clean => {
                        if let Some(r) = self.result.as_mut() {
                            r.busy = None;
                        }
                    }
                },
            }
        }
    }

    fn build_finished(&mut self) {
        let Some(b) = self.build.as_mut() else { return };
        b.finish();
        match b.status {
            Status::Succeeded => {
                let app = b.app.clone();
                let path = b.done_path.clone().unwrap_or_default();
                let took = b.elapsed();
                // Remember it for the next build of this app (a few seconds is no real build).
                if took.as_secs() >= 5 {
                    self.settings.last_builds.insert(app.clone(), took.as_secs());
                    settings::save(&self.settings);
                }
                let mut r = ResultState::new(&app, &path);
                r.version = b.version.clone();
                r.took = took;
                self.result = Some(r);
                self.start(TaskKind::Info, &["--machine", "--info", &app]);
                self.screen = Screen::Done;
                if self.sleep_after {
                    self.sleep_deadline = Some(Instant::now() + Duration::from_secs(SLEEP_COUNTDOWN_SECS));
                }
                self.bounce_dock("\u{2713}");
            }
            Status::Cancelled => {
                self.cancelled_notice = true;
                self.screen = Screen::Select;
            }
            _ => {
                self.screen = Screen::Failed;
                self.bounce_dock("!");
            }
        }
    }

    fn poll_tools(&mut self) {
        if !self.tools_wait {
            return;
        }
        if let Some(when) = self.next_poll {
            if Instant::now() >= when && !self.checking {
                self.next_poll = Some(Instant::now() + Duration::from_secs(4));
                self.start_check();
            }
            self.ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    fn requirements_ok(&self) -> bool {
        self.prereqs.tools.is_ok() && self.prereqs.rust.is_ok() && self.prereqs.target.is_ok()
    }
}

fn theme_preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::Auto => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

/// How a folder is named in texts: "Applications" for the standard folder, else its own name.
fn folder_label(l: Lang, dir: &str) -> String {
    if dir == "/Applications" {
        t(l, K::LocApplications).to_string()
    } else {
        // Only the name of the folder: the buttons stay short. The full path is shown beside them.
        std::path::Path::new(dir)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| settings::pretty(dir))
    }
}

/// A heading in the strongest text colour (white in the dark mode), so that all headings look alike.
fn head(ui: &egui::Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).heading().color(ui.visuals().strong_text_color())
}

fn icon(ui: &mut egui::Ui, kind: Icon) {
    if let Icon::Busy = kind {
        spinner::show(ui, 18.0, true);
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let white = Stroke::new(2.0, Color32::WHITE);
    match kind {
        Icon::Ok => {
            p.circle_filled(c, 9.0, GREEN);
            p.add(Shape::line(
                vec![c + egui::vec2(-4.5, 0.5), c + egui::vec2(-1.5, 3.5), c + egui::vec2(4.5, -3.5)],
                white,
            ));
        }
        Icon::Bad => {
            p.circle_filled(c, 9.0, RED);
            p.line_segment([c + egui::vec2(-3.5, -3.5), c + egui::vec2(3.5, 3.5)], white);
            p.line_segment([c + egui::vec2(-3.5, 3.5), c + egui::vec2(3.5, -3.5)], white);
        }
        Icon::Warn => {
            p.circle_filled(c, 9.0, ORANGE);
            p.line_segment([c + egui::vec2(0.0, -4.5), c + egui::vec2(0.0, 1.5)], white);
            p.circle_filled(c + egui::vec2(0.0, 4.5), 1.3, Color32::WHITE);
        }
        Icon::Unknown => {
            p.circle_stroke(c, 8.0, Stroke::new(1.5, Color32::GRAY));
        }
        Icon::Busy => {}
    }
}

impl Builder {
    /// One row of the requirements list. Returns true when its button was clicked.
    fn req_row(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        state: &Check,
        busy: bool,
        detail: &str,
        button: Option<&str>,
        help: Option<&str>,
    ) -> bool {
        let mut clicked = false;
        let ic = if busy {
            Icon::Busy
        } else {
            match state {
                Check::Ok(_) => Icon::Ok,
                Check::Missing | Check::Other => Icon::Bad,
                Check::Low(_) => Icon::Warn,
                Check::Unknown => Icon::Unknown,
            }
        };
        ui.horizontal(|ui| {
            icon(ui, ic);
            ui.label(RichText::new(label).strong());
            if !detail.is_empty() {
                ui.label(RichText::new(detail).weak());
            }
            if let Some(text) = button {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Grey (disabled) when the requirement is already met or while it is running.
                    let enabled = !state.is_ok() && !busy && *state != Check::Unknown;
                    if ui.add_enabled(enabled, egui::Button::new(text)).clicked() {
                        clicked = true;
                    }
                });
            }
        });
        if let Some(h) = help {
            if !state.is_ok() && *state != Check::Unknown {
                ui.label(RichText::new(h).weak());
                ui.add_space(4.0);
            }
        }
        clicked
    }
}

impl Builder {
    fn ui_select(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        if self.cancelled_notice {
            ui.colored_label(ORANGE, t(l, K::BuildCancelled));
        }
        // ---- requirements ----
        ui.separator();
        let all_ok = self.prereqs_ok();
        let mut toggle = false;
        ui.horizontal(|ui| {
            // Folding arrow and title: a click on either folds or unfolds the section.
            let (_rect, arrow) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
            egui::collapsing_header::paint_default_icon(ui, if self.reqs_open { 1.0 } else { 0.0 }, &arrow);
            let title = ui.add(egui::Label::new(head(ui, t(l, K::Requirements))).sense(egui::Sense::click()));
            if arrow.clicked() || title.clicked() {
                toggle = true;
            }
            // Folded: a spinner while checking, then a green tick (or the problem) behind the title.
            if !self.reqs_open {
                if self.checking || self.tools_wait || self.rust_busy {
                    spinner::show(ui, 18.0, true);
                } else if all_ok {
                    icon(ui, Icon::Ok);
                } else {
                    icon(ui, Icon::Bad);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(!self.checking, egui::Button::new(t(l, K::CheckAgain)))
                    .clicked()
                {
                    self.start_check();
                }
                if self.checking && self.reqs_open {
                    spinner::show(ui, 14.0, true);
                }
            });
        });
        if toggle {
            self.reqs_open = !self.reqs_open;
            self.reqs_user = true;
        }
        ui.add_space(4.0);
        if self.reqs_open {

        let tools = self.prereqs.tools.clone();
        let detail = match &tools {
            Check::Ok(v) => format!("SDK {v}"),
            _ => String::new(),
        };
        if self.req_row(
            ui,
            t(l, K::ReqTools),
            &tools,
            self.tools_wait,
            &if self.tools_wait { t(l, K::InstallingTools).to_string() } else { detail },
            Some(t(l, K::Install)),
            Some(t(l, K::ReqToolsHelp)),
        ) {
            self.tools_wait = true;
            self.next_poll = Some(Instant::now() + Duration::from_secs(4));
            self.start(TaskKind::InstallTools, &["--install-tools"]);
        }

        let rust = self.prereqs.rust.clone();
        let detail = match &rust {
            Check::Ok(v) => v.clone(),
            _ => String::new(),
        };
        let busy_text = if self.rust_busy { t(l, K::InstallingRust).to_string() } else { detail };
        if self.req_row(
            ui,
            t(l, K::ReqRust),
            &rust,
            self.rust_busy,
            &busy_text,
            Some(t(l, K::Install)),
            Some(t(l, K::ReqRustHelp)),
        ) {
            self.rust_busy = true;
            self.last_line.clear();
            self.start(TaskKind::InstallRust, &["--machine", "--install-rust"]);
        }

        let target = self.prereqs.target.clone();
        // The Intel target is added by the same action as Rust itself.
        if self.req_row(
            ui,
            t(l, K::ReqTarget),
            &target,
            self.rust_busy,
            "x86_64-apple-darwin",
            Some(t(l, K::Install)),
            None,
        ) {
            self.rust_busy = true;
            self.last_line.clear();
            self.start(TaskKind::InstallRust, &["--machine", "--install-rust"]);
        }
        if self.rust_busy && !self.last_line.is_empty() {
            ui.label(
                RichText::new(format!("{}: {}", t(l, K::LastLine), steps::translate_line(l, &self.last_line)))
                    .weak()
                    .small(),
            );
        }

        let disk = self.prereqs.disk.clone();
        let detail = match &disk {
            Check::Ok(g) | Check::Low(g) => format!("{g} {} {}", t(l, K::GigabyteShort), t(l, K::Free)),
            _ => String::new(),
        };
        self.req_row(ui, t(l, K::ReqDisk), &disk, false, &detail, None, Some(t(l, K::ReqDiskHelp)));

        let arch = self.prereqs.arch.clone();
        let detail = if self.prereqs.macos.is_empty() {
            String::new()
        } else {
            format!("{} {}", t(l, K::MacosVersion), self.prereqs.macos)
        };
        self.req_row(ui, t(l, K::ReqArch), &arch, false, &detail, None, Some(t(l, K::ReqArchHelp)));
        }

        // ---- app list ----
        ui.add_space(8.0);
        ui.separator();
        ui.label(head(ui, t(l, K::ChooseApp)));
        ui.add_space(4.0);
        self.location_row(ui);
        ui.add_space(4.0);
        if !self.installed.is_empty() {
            ui.add(egui::Label::new(RichText::new(t(l, K::UpdateNote)).color(GREEN)).wrap());
            ui.add_space(4.0);
        }
        ui.horizontal(|ui| {
            let (mut fi, mut fu) = (self.settings.filter_installed, self.settings.filter_updates);
            let changed = ui.checkbox(&mut fi, t(l, K::FilterInstalled)).changed()
                | ui.checkbox(&mut fu, t(l, K::FilterUpdates)).changed();
            if changed {
                self.settings.filter_installed = fi;
                self.settings.filter_updates = fu;
                settings::save(&self.settings);
            }
        });
        ui.add_space(4.0);
        let list_height = (ui.available_height() - 8.0).max(120.0);
        // A scroll bar that takes its own space instead of floating over the last column.
        ui.spacing_mut().scroll.floating = false;
        let show_status = !self.installed.is_empty();
        egui::ScrollArea::vertical().max_height(list_height).auto_shrink([false, false]).show(ui, |ui| {
            let mut shown = 0;
            for i in 0..self.apps.len() {
                let selected = self.selected == Some(i);
                let (name, descr) = {
                    let a = &self.apps[i];
                    (a.name.clone(), app_description(l, &a.name, &a.descr))
                };
                // Display filters: only installed apps, and/or only apps that have an update.
                if (self.settings.filter_installed || self.settings.filter_updates) && !self.installed.contains_key(&name) {
                    continue;
                }
                if self.settings.filter_updates && !self.update_available(&name) {
                    continue;
                }
                shown += 1;
                // Only apps that are installed get a status; the column exists when any app is.
                let status: Option<(String, Color32)> = self.installed.get(&name).map(|v| {
                    let latest = self.latest.get(&name).map(|s| s.as_str());
                    let update = self.update_available(&name);
                    (installed_status(l, v, latest, update), if update { ORANGE } else { GREEN })
                });
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(150.0, 24.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_min_size(egui::vec2(150.0, 24.0));
                            if ui.selectable_label(selected, name.as_str()).clicked() {
                                self.selected = Some(i);
                            }
                        },
                    );
                    if show_status {
                        ui.allocate_ui_with_layout(
                            egui::vec2(190.0, 24.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_min_size(egui::vec2(190.0, 24.0));
                                if let Some((text, color)) = &status {
                                    ui.label(RichText::new(text.as_str()).color(*color));
                                }
                            },
                        );
                    }
                    ui.label(descr);
                });
            }
            if shown == 0 {
                ui.label(RichText::new(t(l, K::NoAppMatches)).weak());
            }
        });
    }

    fn ui_building(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        let Some(b) = self.build.as_ref() else { return };
        ui.separator();
        ui.label(head(ui, i18n::building_title(l, &b.app, &b.version)));
        ui.label(i18n::elapsed(l, &format_duration(b.elapsed())));
        if let Some(secs) = self.settings.last_builds.get(&b.app) {
            ui.label(RichText::new(i18n::last_build_took(l, &format_took(Duration::from_secs(*secs)))).weak());
        }
        ui.label(RichText::new(t(l, K::WaitHint)).weak());
        ui.add_space(8.0);
        let running = b.status == Status::Running;
        let last = b.steps.len().saturating_sub(1);
        for (i, step) in b.steps.iter().enumerate() {
            ui.horizontal(|ui| {
                if i == last && running {
                    spinner::show(ui, 18.0, !b.paused);
                } else {
                    icon(ui, Icon::Ok);
                }
                ui.label(steps::translate(l, step));
            });
        }
        if running {
            // Two bars: the preparation (steps, download, dependencies), then the compiling itself.
            let width = ui.available_width().min(520.0);
            let prep = (b.prep_fraction() * 100.0).round() as u32;
            ui.add_space(4.0);
            ui.add(egui::ProgressBar::new(prep as f32 / 100.0).text(i18n::prep_text(l, prep)).desired_width(width));
            if let (Some((n, total)), Some(pct)) = (b.progress, b.percent()) {
                ui.add_space(4.0);
                ui.add(
                    egui::ProgressBar::new(pct as f32 / 100.0)
                        .text(i18n::progress_text(l, n.min(total), total, pct))
                        .desired_width(width),
                );
            }
            ui.add_space(6.0);
        }
        if b.paused {
            ui.add(egui::Label::new(RichText::new(t(l, K::PausedNote)).strong()).wrap());
            ui.add_space(4.0);
        }
        if running {
            let line: String = steps::translate_line(l, b.last_log_line()).chars().take(110).collect();
            if !line.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(line).weak().monospace());
            }
            self.ctx.request_repaint_after(Duration::from_secs(1));
        }
        ui.add_space(8.0);
        self.log_view(ui);
    }

    fn log_view(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        let Some(b) = self.build.as_ref() else { return };
        egui::CollapsingHeader::new(t(l, K::ShowLog))
            .default_open(self.show_log)
            .show(ui, |ui| {
                if logview::show(ui, l, &b.log, &mut self.log_menu) {
                    self.copied_at = Some(Instant::now());
                }
            });
    }

    fn ui_failed(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        let Some(b) = self.build.as_ref() else { return };
        ui.separator();
        ui.horizontal(|ui| {
            icon(ui, Icon::Bad);
            ui.label(head(ui, t(l, K::BuildFailedTitle)));
        });
        ui.add_space(4.0);
        if let Some(e) = &b.error {
            ui.label(format!("{}: {}", t(l, K::ErrorPrefix), steps::translate(l, e)));
        }
        let hint = match b.kind.as_deref() {
            Some("undefined-symbols") => K::HintUndefined,
            Some("framework-not-found") => K::HintFramework,
            Some("patch") => K::HintPatch,
            _ => K::HintGeneric,
        };
        ui.add_space(4.0);
        ui.label(t(l, hint));
        ui.add_space(8.0);
        let log_path = b.log_path.clone();
        ui.horizontal(|ui| {
            if ui.button(t(l, K::ReportIssue)).clicked() {
                backend::run_detached("/usr/bin/open", &[ISSUES_URL]);
            }
            // The log kept in Craftalina itself: it also exists when the failure came before the
            // build log file was created (for example a patch that does not apply).
            let just_copied = self.copied_at.is_some_and(|c| c.elapsed() < Duration::from_millis(2500));
            let label = if just_copied { t(l, K::LogCopied) } else { t(l, K::CopyLog) };
            if ui.button(label).clicked() {
                let text: Vec<&str> = b.log.iter().map(|s| s.as_str()).collect();
                ui.ctx().copy_text(text.join("\n"));
                self.copied_at = Some(Instant::now());
            }
            if just_copied {
                // Come back after the note is due to disappear.
                ui.ctx().request_repaint_after(Duration::from_millis(2600));
            }
            if let Some(p) = &log_path {
                if ui.button(t(l, K::OpenLogInFinder)).clicked() {
                    backend::run_detached("/usr/bin/open", &["-R", p]);
                }
            }
        });
        ui.add_space(8.0);
        self.log_view(ui);
    }

    fn ui_done(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        let comma = l != Lang::En;
        let mut copy = false;
        let mut delete = false;
        let default_target = self.install_dir().unwrap_or_else(|| "/Applications".to_string());
        let Some(r) = self.result.as_mut() else { return };
        ui.separator();
        ui.horizontal(|ui| {
            icon(ui, Icon::Ok);
            ui.label(head(ui, i18n::built_title(l, &r.app, &r.version)));
        });
        if r.app_path.is_empty() {
            ui.label(t(l, K::NotAnApp));
            return;
        }
        ui.label(RichText::new(i18n::build_time(l, &format_took(r.took))).weak());
        ui.add(egui::Label::new(RichText::new(t(l, K::UpdateNote)).color(GREEN)).wrap());
        ui.add_space(4.0);
        // After "delete" the finished app in the build folder is gone as well.
        if r.cleaned_kb.is_none() {
            ui.label(RichText::new(&r.app_path).weak());
            ui.horizontal(|ui| {
                if ui.button(t(l, K::ShowInFinder)).clicked() {
                    backend::run_detached("/usr/bin/open", &["-R", &r.app_path]);
                }
                if ui.button(t(l, K::OpenApp)).clicked() {
                    backend::run_detached("/usr/bin/open", &[&r.app_path]);
                }
            });
        }

        // ---- copy to Applications ----
        ui.add_space(10.0);
        ui.separator();
        // Where the app goes: where an installed copy already is, else the chosen folder.
        let target = match &r.installed_path {
            Some(p) => std::path::Path::new(p)
                .parent()
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default(),
            None => default_target,
        };
        let folder = folder_label(l, &target);
        ui.label(RichText::new(i18n::install_section(l, &folder)).strong());
        if target != "/Applications" && r.installed_path.is_none() {
            ui.label(RichText::new(settings::pretty(&target)).weak());
        }
        if let Some(path) = &r.copied_to {
            ui.horizontal(|ui| {
                icon(ui, Icon::Ok);
                ui.label(i18n::copied_to(l, &folder));
            });
            ui.label(RichText::new(path).weak());
            if ui.button(t(l, K::OpenApp)).clicked() {
                backend::run_detached("/usr/bin/open", &[path]);
            }
        } else {
            if let Some(p) = &r.installed_path {
                ui.label(RichText::new(i18n::already_installed(l, &r.installed_version, p)).weak());
            }
            let label = if r.busy == Some(Busy::Copying) {
                t(l, K::CopyingNow).to_string()
            } else {
                i18n::copy_button(l, &folder, r.installed_path.is_some())
            };
            if ui.add_enabled(r.busy.is_none(), egui::Button::new(label)).clicked() {
                copy = true;
            }
        }
        if let Some(e) = &r.error {
            ui.colored_label(RED, steps::translate(l, e));
        }

        // ---- clean up ----
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new(t(l, K::CleanupSection)).strong());
        let size = format_size(r.size_kb, comma);
        if let Some(kb) = r.cleaned_kb {
            ui.horizontal(|ui| {
                icon(ui, Icon::Ok);
                ui.label(i18n::deleted_note(l, &format_size(kb, comma)));
            });
        } else if r.kept {
            ui.label(t(l, K::KeptNote));
        } else {
            ui.label(RichText::new(i18n::cleanup_text(l, &size)).weak());
            let can_delete = r.copied_to.is_some() && r.busy.is_none();
            ui.horizontal(|ui| {
                if ui.add_enabled(r.busy.is_none(), egui::Button::new(t(l, K::KeepFiles))).clicked() {
                    r.kept = true;
                }
                let label = if r.busy == Some(Busy::Cleaning) {
                    t(l, K::DeletingNow).to_string()
                } else {
                    i18n::delete_button(l, &size)
                };
                if ui.add_enabled(can_delete, egui::Button::new(label)).clicked() {
                    delete = true;
                }
            });
            if r.copied_to.is_none() {
                ui.label(RichText::new(t(l, K::DeleteNeedsCopy)).weak());
            }
        }

        let app = r.app.clone();
        if copy {
            r.busy = Some(Busy::Copying);
        }
        if delete {
            r.busy = Some(Busy::Cleaning);
        }
        if copy {
            self.start(TaskKind::Copy, &["--machine", "--copy", &app]);
        }
        if delete {
            self.start(TaskKind::Clean, &["--machine", "--clean", &app]);
        }
    }
}

impl eframe::App for Builder {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.log_menu.filter_input(raw_input);
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.preparing {
            if let Ok(script) = self.prep_rx.try_recv() {
                self.script_ready(script);
            }
        }
        self.poll_refresh();
        self.drain_events();
        self.poll_tools();
        let l = self.lang;

        // The badge on the Dock icon goes away as soon as the window is in front.
        if self.badge_shown && self.ctx.input(|i| i.viewport().focused) == Some(true) {
            menu::dock_badge(None);
            self.badge_shown = false;
        }

        // Closing the window while a build runs asks first; the build is stopped when it is closed.
        if self.ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.build_running() {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
        // Cmd+Q from the menu bar: same question as for the close button.
        if self.quit_rx.as_ref().is_some_and(|rx| rx.try_iter().count() > 0) {
            if self.build_running() {
                self.confirm_close = true;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            } else {
                self.allow_close = true;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        // The countdown before the Mac goes to sleep.
        if let Some(deadline) = self.sleep_deadline {
            if Instant::now() >= deadline {
                self.sleep_deadline = None;
                backend::run_detached("/usr/bin/pmset", &["sleepnow"]);
            } else {
                self.ctx.request_repaint_after(Duration::from_millis(500));
            }
        }

        // The bottom panel has to be added before the central one.
        if self.script.is_some() {
            egui::Panel::bottom("bottom").show(root, |ui| {
                ui.add_space(6.0);
                if matches!(self.screen, Screen::Select) {
                    let mut opts = self.settings.clone();
                    ui.checkbox(&mut opts.dmg, t(l, K::OptDmg));
                    ui.checkbox(&mut opts.skip_cli, t(l, K::OptSkipCli));
                    ui.add(egui::Label::new(RichText::new(t(l, K::OptSkipCliNote)).weak().small()).wrap());
                    ui.horizontal(|ui| {
                        ui.label(t(l, K::PriorityLabel));
                        let shown = match opts.priority {
                            settings::Priority::Standard => t(l, K::PriorityStandard),
                            settings::Priority::Background => t(l, K::PriorityBackground),
                        };
                        egui::ComboBox::from_id_salt("priority").selected_text(shown).show_ui(ui, |ui| {
                            ui.selectable_value(&mut opts.priority, settings::Priority::Standard, t(l, K::PriorityStandard));
                            ui.selectable_value(&mut opts.priority, settings::Priority::Background, t(l, K::PriorityBackground));
                        });
                    });
                    if opts != self.settings {
                        self.settings = opts;
                        settings::save(&self.settings);
                    }
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| match self.screen {
                    Screen::Select => {
                        let ready = self.selected.is_some()
                            && self.requirements_ok()
                            && !self.rust_busy
                            && !self.tools_wait;
                        let update = self.selected.map(|i| self.update_available(&self.apps[i].name)).unwrap_or(false);
                        let label = if update { t(l, K::UpdateBtn) } else { t(l, K::Build) };
                        if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                            if let Some(i) = self.selected {
                                let name = self.apps[i].name.clone();
                                self.start_build(&name);
                            }
                        }
                        let hint = if self.selected.is_none() {
                            t(l, K::PickFirst)
                        } else if !self.requirements_ok() {
                            t(l, K::NeedRequirements)
                        } else {
                            ""
                        };
                        ui.label(RichText::new(hint).weak());
                    }
                    Screen::Building => {
                        let cancelling = self.build.as_ref().map(|b| b.cancel_requested).unwrap_or(false);
                        let paused = self.build.as_ref().is_some_and(|b| b.paused);
                        let can_pause = self.build.as_ref().is_some_and(|b| b.can_pause());
                        if paused {
                            if ui.add_enabled(!cancelling, egui::Button::new(t(l, K::Resume))).clicked() {
                                self.resume_build();
                            }
                        } else if ui.add_enabled(can_pause && !cancelling, egui::Button::new(t(l, K::Pause))).clicked() {
                            self.pause_build();
                        }
                        let label = if cancelling { t(l, K::Cancelling) } else { t(l, K::Cancel) };
                        if ui.add_enabled(!cancelling, egui::Button::new(label)).clicked() {
                            self.confirm_cancel = true;
                        }
                        ui.checkbox(&mut self.sleep_after, t(l, K::SleepAfter));
                    }
                    Screen::Done | Screen::Failed => {
                        let busy = self.result.as_ref().map(|r| r.busy.is_some()).unwrap_or(false);
                        if let Some(deadline) = self.sleep_deadline {
                            let secs = deadline.saturating_duration_since(Instant::now()).as_secs() + 1;
                            ui.label(RichText::new(i18n::sleep_countdown(l, secs)).strong());
                            if ui.button(t(l, K::SleepCancel)).clicked() {
                                self.sleep_deadline = None;
                            }
                        }
                        if ui.add_enabled(!busy, egui::Button::new(t(l, K::BackToList))).clicked() {
                            self.sleep_deadline = None;
                            self.screen = Screen::Select;
                            self.build = None;
                            self.result = None;
                            self.start_check();
                            self.refresh_installed();
                        }
                    }
                });
                ui.add_space(6.0);
            });
        }

        egui::CentralPanel::default().show(root, |ui| {
            ui.horizontal(|ui| {
                ui.label(head(ui, t(l, K::Title)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.selectable_value(&mut self.lang, Lang::Es, "ES");
                    ui.selectable_value(&mut self.lang, Lang::De, "DE");
                    ui.selectable_value(&mut self.lang, Lang::En, "EN");
                    ui.separator();
                    // Laid out from the right: light, automatic, dark from the left.
                    let before = self.settings.theme;
                    let current = &mut self.settings.theme;
                    if themeicon::button(ui, *current == Theme::Dark, themeicon::Symbol::Moon).on_hover_text(t(l, K::ThemeDark)).clicked() {
                        *current = Theme::Dark;
                    }
                    ui.selectable_value(current, Theme::Auto, "Auto").on_hover_text(t(l, K::ThemeAuto));
                    if themeicon::button(ui, *current == Theme::Light, themeicon::Symbol::Sun).on_hover_text(t(l, K::ThemeLight)).clicked() {
                        *current = Theme::Light;
                    }
                    if self.settings.theme != before {
                        ui.ctx().set_theme(theme_preference(self.settings.theme));
                        settings::save(&self.settings);
                    }
                });
            });
            ui.label(RichText::new(t(l, K::Subtitle)).weak());
            ui.add_space(8.0);

            if self.preparing {
                ui.separator();
                ui.horizontal(|ui| {
                    spinner::show(ui, 18.0, true);
                    ui.label(t(l, K::Preparing));
                });
                return;
            }
            if self.script.is_none() {
                ui.separator();
                ui.colored_label(RED, t(l, K::ScriptMissingTitle));
                ui.label(t(l, K::ScriptMissingText));
                return;
            }
            match self.screen {
                Screen::Select => self.ui_select(ui),
                Screen::Building => self.ui_building(ui),
                Screen::Failed => self.ui_failed(ui),
                Screen::Done => self.ui_done(ui),
            }
        });

        if self.confirm_cancel && !self.build_running() {
            self.confirm_cancel = false;
        }
        if self.confirm_cancel {
            let (mut keep, mut stop) = (false, false);
            let ctx = self.ctx.clone();
            egui::Window::new(t(l, K::CancelTitle))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(&ctx, |ui| {
                    ui.label(t(l, K::CancelText));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        keep = ui.button(t(l, K::CloseKeep)).clicked();
                        stop = ui.button(t(l, K::CancelYes)).clicked();
                    });
                });
            if keep {
                self.confirm_cancel = false;
            }
            if stop {
                self.confirm_cancel = false;
                self.cancel_build();
            }
        }
        if self.confirm_close && !self.build_running() {
            self.confirm_close = false;
        }
        if self.confirm_close {
            let (mut keep, mut quit) = (false, false);
            let ctx = self.ctx.clone();
            egui::Window::new(t(l, K::CloseTitle))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(&ctx, |ui| {
                    ui.label(t(l, K::CloseText));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        keep = ui.button(t(l, K::CloseKeep)).clicked();
                        quit = ui.button(t(l, K::CloseQuit)).clicked();
                    });
                });
            if keep {
                self.confirm_close = false;
            }
            if quit {
                self.confirm_close = false;
                self.allow_close = true;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Closing the window must not leave a build running in the background.
        self.cancel_build();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Craftalina")
            .with_inner_size([780.0, 720.0])
            .with_min_inner_size([640.0, 560.0])
            // An empty icon: otherwise eframe sets its own Dock icon from a buffer that is freed
            // right after, which crashes macOS when it redraws the Dock icon later.
            .with_icon(egui::IconData::default()),
        ..Default::default()
    };
    eframe::run_native(
        "Craftalina",
        options,
        Box::new(|cc| {
            let mut b = Builder::new(&cc.egui_ctx);
            b.quit_rx = menu::install(&cc.egui_ctx, b.lang);
            Ok(Box::new(b))
        }),
    )
}
