use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use iced::widget::{container, row, stack};
use iced::{Border, Color, Element, Length, Padding, Subscription, Task, Theme, keyboard, window};
use recovery_core::actions::{self, InstallOrigin, RebuildLaunch, ShellPage};
use recovery_core::context::RecoveryPaths;
use recovery_core::doctor::{self, DoctorReport};
use recovery_core::ledger::{self, LedgerSnapshot, UnitStatus};
use recovery_core::logs::{self, LogEntry, LogGroupBy, LogSummary};
use recovery_core::theme::{self as core_theme, AnimType, AppearanceHints, Scheme, ThemeStamp};

use crate::components::background_shapes::ShapeField;
use crate::components::motion::AnimValue;
use crate::components::motion::lerp_color;
use crate::components::shape::CYCLE_SHAPE_COUNT;
use crate::components::sidebar::{PANE_MARGIN, content_pane_size, sidebar};
use crate::routes::{Route, Tab};
use crate::theme::UiTheme;
use crate::views;

pub const DEFAULT_WINDOW_WIDTH: f32 = 1080.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 720.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemDialog {
    Kill,
    Reinstall,
    Uninstall,
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,
    SelectTab(Tab),
    OpenRoute(Route),
    NavigateBack,
    Escape,
    ToggleLogsMode,
    RefreshLogs,
    SetLogsGroupBy(LogGroupBy),
    SetLogsQuery(String),
    ToggleLogGroup(String, bool),
    TogglePinLogGroup(String),
    EnterLogGroup(String),
    ExitLogGroup(String),
    CopyLog,
    CopyLogDone(Result<String, String>),
    RunDoctor,
    RunDoctorAutoFix,
    RunDoctorFix(String),
    ToggleDoctorDryRun,
    ToggleDoctorCheck(String),
    ToggleDoctorFix(String),
    OpenDoctorFixUi(String, String),
    CopyDoctorCommand(String),
    CopyDoctorDone(Result<String, String>),
    RestartShell,
    StopShell,
    TurnPluginsOn,
    LaunchUpdate,
    CopyCrashReport,
    CopySystemCommand(String),
    OpenIssueUrl,
    OpenSystemDialog(SystemDialog),
    CloseSystemDialog,
    ConfirmSystemDialog(SystemDialog),
    InstallOriginLoaded(InstallOrigin),
    SystemActionDone(Result<String, String>),
    SystemNotice(Result<String, String>),
    CrashReportCopied(Result<String, String>),
    WindowResized(f32, f32),
    CheckThemeReload,
    ThemeReloaded(ThemeStamp, Box<(Scheme, AppearanceHints)>),
    ShortcutTab(Tab),
    ShortcutRefresh,
    Frame(Instant),
    UnitStatusLoaded(u64, Result<UnitStatus, String>),
    DoctorLoaded(u64, Result<DoctorReport, String>),
    LogsLoaded(u64, Result<Vec<LogEntry>, String>),
}

pub struct RecoveryApp {
    paths: RecoveryPaths,
    pub theme: UiTheme,
    theme_stamp: ThemeStamp,
    pub route: Route,
    pub unit_status: Option<UnitStatus>,
    pub unit_failed: bool,
    unit_req_id: u64,
    pending_restart_verify: bool,
    pub doctor: Option<DoctorReport>,
    pub doctor_busy: bool,
    pub doctor_dry_run: bool,
    pub doctor_error: Option<String>,
    pub doctor_status: Option<String>,
    doctor_req_id: u64,
    pub expanded_checks: HashSet<String>,
    pub expanded_fixes: HashSet<String>,
    pub logs: Vec<LogEntry>,
    pub logs_loaded: bool,
    pub logs_error: Option<String>,
    logs_req_id: u64,
    pub logs_raw: bool,
    pub logs_group_by: LogGroupBy,
    pub logs_query: String,
    collapsed_overrides: HashMap<String, bool>,
    pub pinned_log_groups: HashSet<String>,
    pub hovered_log_group: Option<String>,
    pub copy_status: Option<String>,
    pub log_summary: LogSummary,
    pub ledger: LedgerSnapshot,
    pub install_origin: Option<InstallOrigin>,
    pub terminal_available: bool,
    pub system_busy: bool,
    pub system_status: Option<String>,
    pub system_manual_cmd: Option<String>,
    pub system_dialog: Option<SystemDialog>,
    pub modal_closing: bool,
    pub home_badge_scale: AnimValue,
    pub home_badge_color_t: AnimValue,
    pub home_prev_colors: (Color, Color, Color),
    pub doctor_ring_ratio: AnimValue,
    pub doctor_spinner_phase: f32,
    doctor_check_chevrons: HashMap<String, AnimValue>,
    doctor_fix_chevrons: HashMap<String, AnimValue>,
    pub modal_scrim: AnimValue,
    pub modal_progress: AnimValue,
    pub page_transition: AnimValue,
    pub page_dir: f32,
    pub prev_tab: Tab,
    pub nav_active_t: AnimValue,
    pub bg_shapes: ShapeField,
    pub home_shape_phase: f32,
    last_frame: Option<Instant>,
    window_width: f32,
    window_height: f32,
}

fn theme_watch_subscription(
    targets: &[PathBuf; 4],
) -> std::pin::Pin<Box<dyn iced::futures::Stream<Item = Message> + Send>> {
    let paths = targets.to_vec();
    Box::pin(iced::stream::channel(4, async move |mut output| {
        let Ok((_watcher, mut rx)) = core_theme::start_theme_watcher(&paths) else {
            return;
        };
        while core_theme::next_theme_change(&mut rx).await {
            let _ = output.try_send(Message::CheckThemeReload);
        }
    }))
}

impl RecoveryApp {
    pub fn boot(paths: RecoveryPaths, theme: UiTheme) -> (Self, Task<Message>) {
        let ledger = ledger::read_ledger(&paths);
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0)
            ^ u64::from(std::process::id());
        let (main_w, main_h) = content_pane_size(DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT);
        let bg_shapes = ShapeField::seeded(seed, main_w, main_h);
        let initial_colors = (
            theme.surface_container_highest(),
            theme.outline_variant(),
            theme.on_surface_variant(),
        );
        let theme_stamp = ThemeStamp::capture(
            &paths.scheme_json,
            &paths.kdeglobals,
            &paths.shell_json,
            &paths.tokens_json,
        );
        let app = Self {
            paths: paths.clone(),
            theme,
            theme_stamp,
            route: Route::Home,
            unit_status: None,
            unit_failed: false,
            unit_req_id: 0,
            pending_restart_verify: false,
            doctor: None,
            doctor_busy: true,
            doctor_dry_run: false,
            doctor_error: None,
            doctor_status: None,
            doctor_req_id: 0,
            expanded_checks: HashSet::new(),
            expanded_fixes: HashSet::new(),
            logs: Vec::new(),
            logs_loaded: false,
            logs_error: None,
            logs_req_id: 0,
            logs_raw: false,
            logs_group_by: LogGroupBy::Severity,
            logs_query: String::new(),
            collapsed_overrides: HashMap::new(),
            pinned_log_groups: HashSet::new(),
            hovered_log_group: None,
            copy_status: None,
            log_summary: LogSummary::default(),
            ledger,
            install_origin: None,
            terminal_available: actions::terminal_available(),
            system_busy: false,
            system_status: None,
            system_manual_cmd: None,
            system_dialog: None,
            modal_closing: false,
            home_badge_scale: AnimValue::snapped(1.0),
            home_badge_color_t: AnimValue::snapped(1.0),
            home_prev_colors: initial_colors,
            doctor_ring_ratio: AnimValue::snapped(0.0),
            doctor_spinner_phase: 0.0,
            doctor_check_chevrons: HashMap::new(),
            doctor_fix_chevrons: HashMap::new(),
            modal_scrim: AnimValue::snapped(0.0),
            modal_progress: AnimValue::snapped(0.0),
            page_transition: AnimValue::snapped(1.0),
            page_dir: 1.0,
            prev_tab: Tab::Home,
            nav_active_t: AnimValue::snapped(1.0),
            bg_shapes,
            home_shape_phase: 0.0,
            last_frame: None,
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
        };
        let p1 = paths.clone();
        let p2 = paths.clone();
        let p3 = paths.clone();
        let p4 = paths;
        let task = Task::batch([
            Task::perform(
                async move {
                    actions::fetch_unit_status(&p1)
                        .await
                        .map_err(|e| e.to_string())
                },
                |res| Message::UnitStatusLoaded(0, res),
            ),
            Task::perform(
                async move { doctor::run_scan(&p2).await.map_err(|e| e.to_string()) },
                |res| Message::DoctorLoaded(0, res),
            ),
            Task::perform(
                async move { logs::fetch_journal(&p3).await.map_err(|e| e.to_string()) },
                |res| Message::LogsLoaded(0, res),
            ),
            Task::perform(
                async move { actions::probe_install_origin(&p4).await },
                Message::InstallOriginLoaded,
            ),
        ]);
        (app, task)
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        self.unit_status
            .as_ref()
            .is_some_and(UnitStatus::is_running)
    }

    #[must_use]
    pub fn is_group_collapsed(&self, key: &str, default_collapsed: bool) -> bool {
        self.collapsed_overrides
            .get(key)
            .copied()
            .unwrap_or(default_collapsed)
    }

    #[must_use]
    pub fn title(&self) -> String {
        "Caelestia Recovery".into()
    }

    #[must_use]
    pub fn iced_theme(&self) -> Theme {
        self.theme.to_iced_theme()
    }

    fn any_anim_active(&self) -> bool {
        self.home_badge_scale.is_active()
            || self.home_badge_color_t.is_active()
            || self.doctor_ring_ratio.is_active()
            || (self.doctor_busy && self.theme.anim_enabled())
            || self
                .doctor_check_chevrons
                .values()
                .any(AnimValue::is_active)
            || self.doctor_fix_chevrons.values().any(AnimValue::is_active)
            || self.modal_scrim.is_active()
            || self.modal_progress.is_active()
            || self.page_transition.is_active()
            || self.nav_active_t.is_active()
    }

    #[must_use]
    pub fn doctor_check_chevron_t(&self, id: &str) -> f32 {
        self.doctor_check_chevrons.get(id).map_or_else(
            || {
                if self.expanded_checks.contains(id) {
                    1.0
                } else {
                    0.0
                }
            },
            AnimValue::value,
        )
    }

    #[must_use]
    pub fn doctor_fix_chevron_t(&self, id: &str) -> f32 {
        self.doctor_fix_chevrons.get(id).map_or_else(
            || {
                if self.expanded_fixes.contains(id) {
                    1.0
                } else {
                    0.0
                }
            },
            AnimValue::value,
        )
    }

    fn start_chevron_anim(&mut self, is_fix: bool, id: String, target: f32) {
        self.prepare_anim();
        let hints = self.theme.anim_hints();
        let start_val = 1.0 - target;
        let map = if is_fix {
            &mut self.doctor_fix_chevrons
        } else {
            &mut self.doctor_check_chevrons
        };
        map.entry(id)
            .or_insert_with(|| AnimValue::snapped(start_val))
            .start_typed(target, hints, AnimType::FastSpatial);
    }

    fn prepare_anim(&mut self) {
        if !self.any_anim_active() {
            self.last_frame = None;
        }
    }

    fn displayed_home_colors(&self) -> (Color, Color, Color) {
        let t = &self.theme;
        let (target_fill, target_ring, target_fg) = match (&self.unit_status, self.unit_failed) {
            (Some(s), _) if s.is_running() => {
                (t.success_container(), t.success(), t.on_success_container())
            }
            (Some(_), _) => (t.error_container(), t.error(), t.on_error_container()),
            _ => (
                t.surface_container_highest(),
                t.outline_variant(),
                t.on_surface_variant(),
            ),
        };
        let k = self.home_badge_color_t.value();
        let (pf, pr, pfg) = self.home_prev_colors;
        (
            lerp_color(pf, target_fill, k),
            lerp_color(pr, target_ring, k),
            lerp_color(pfg, target_fg, k),
        )
    }

    fn trigger_home_badge_anim(&mut self, prev_colors: (Color, Color, Color)) {
        self.prepare_anim();
        let pop_scale = self.theme.motion().badge_pop_scale;
        let hints = self.theme.anim_hints();
        self.home_prev_colors = prev_colors;
        self.home_badge_scale = AnimValue::snapped(pop_scale);
        self.home_badge_scale
            .start_typed(1.0, hints, AnimType::DefaultSpatial);
        self.home_badge_color_t = AnimValue::snapped(0.0);
        self.home_badge_color_t
            .start_typed(1.0, hints, AnimType::Color);
    }

    #[must_use]
    pub const fn is_restarting(&self) -> bool {
        self.pending_restart_verify
    }

    fn next_unit_req_id(&mut self) -> u64 {
        self.unit_req_id = self.unit_req_id.wrapping_add(1);
        self.unit_req_id
    }

    fn refresh_unit_status_task(&mut self) -> Task<Message> {
        let req_id = self.next_unit_req_id();
        let p = self.paths.clone();
        Task::perform(
            async move {
                actions::fetch_unit_status(&p)
                    .await
                    .map_err(|e| e.to_string())
            },
            move |res| Message::UnitStatusLoaded(req_id, res),
        )
    }

    fn verify_unit_status_tasks(&mut self) -> Task<Message> {
        let req_id = self.next_unit_req_id();
        let delays = [
            Duration::from_millis(1500),
            Duration::from_millis(3500),
            Duration::from_millis(6000),
        ];
        Task::batch(delays.into_iter().map(|delay| {
            let p = self.paths.clone();
            Task::perform(
                async move {
                    actions::fetch_unit_status_after(&p, delay)
                        .await
                        .map_err(|e| e.to_string())
                },
                move |res| Message::UnitStatusLoaded(req_id, res),
            )
        }))
    }

    fn theme_reload_task(&self) -> Task<Message> {
        let prev = self.theme_stamp;
        let scheme = self.paths.scheme_json.clone();
        let kdeglobals = self.paths.kdeglobals.clone();
        let shell_json = self.paths.shell_json.clone();
        let tokens_json = self.paths.tokens_json.clone();
        Task::perform(
            async move {
                core_theme::reload_if_changed(prev, scheme, kdeglobals, shell_json, tokens_json)
                    .await
            },
            |res| match res {
                Some((stamp, scheme, appearance)) => {
                    Message::ThemeReloaded(stamp, Box::new((scheme, appearance)))
                }
                None => Message::Noop,
            },
        )
    }

    fn refresh_logs_task(&mut self) -> Task<Message> {
        self.logs_req_id = self.logs_req_id.wrapping_add(1);
        let req_id = self.logs_req_id;
        self.logs_loaded = false;
        self.logs_error = None;
        self.copy_status = None;
        self.hovered_log_group = None;
        let p = self.paths.clone();
        Task::perform(
            async move { logs::fetch_journal(&p).await.map_err(|e| e.to_string()) },
            move |res| Message::LogsLoaded(req_id, res),
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let win_events = window::events().filter_map(|(_, event)| match event {
            window::Event::Resized(size) => Some(Message::WindowResized(size.width, size.height)),
            window::Event::Focused => Some(Message::CheckThemeReload),
            _ => None,
        });
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                repeat: false,
                ..
            } => match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Message::Escape),
                _ if modifiers.command() && !modifiers.alt() => {
                    let ch = key.to_latin(physical_key)?.to_ascii_lowercase();
                    match ch {
                        'r' => Some(Message::ShortcutRefresh),
                        '1' => Some(Message::ShortcutTab(Tab::Home)),
                        '2' => Some(Message::ShortcutTab(Tab::Logs)),
                        '3' => Some(Message::ShortcutTab(Tab::Doctor)),
                        '4' => Some(Message::ShortcutTab(Tab::System)),
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        });
        let theme_targets = [
            self.paths.scheme_json.clone(),
            self.paths.kdeglobals.clone(),
            self.paths.shell_json.clone(),
            self.paths.tokens_json.clone(),
        ];
        let theme_watch = Subscription::run_with(theme_targets, theme_watch_subscription);
        let drifting =
            self.route.top_level() == Tab::Home && self.is_running() && self.theme.anim_enabled();
        if drifting || self.any_anim_active() {
            let frames = window::frames().map(Message::Frame);
            Subscription::batch([win_events, keys, theme_watch, frames])
        } else {
            Subscription::batch([win_events, keys, theme_watch])
        }
    }

    fn sync_bg_bounds(&mut self) {
        let (main_w, main_h) = content_pane_size(self.window_width, self.window_height);
        self.bg_shapes.set_bounds(main_w, main_h);
    }

    fn begin_doctor_request(&mut self) -> (u64, RecoveryPaths) {
        self.doctor_req_id = self.doctor_req_id.wrapping_add(1);
        self.doctor_busy = true;
        self.doctor_error = None;
        self.doctor_status = None;
        (self.doctor_req_id, self.paths.clone())
    }

    fn set_route(&mut self, route: Route) {
        if self.route == route {
            return;
        }
        let old_tab = self.route.top_level();
        let new_tab = route.top_level();
        let dir = if old_tab != new_tab {
            if new_tab.index() > old_tab.index() {
                1.0
            } else {
                -1.0
            }
        } else if matches!(route, Route::DoctorArea(_)) {
            1.0
        } else {
            -1.0
        };
        self.prepare_anim();
        let hints = self.theme.anim_hints();
        self.page_dir = dir;
        self.page_transition = AnimValue::snapped(0.0);
        self.page_transition
            .start_typed(1.0, hints, AnimType::SlowEffects);
        if old_tab != new_tab {
            self.prev_tab = old_tab;
            self.nav_active_t = AnimValue::snapped(0.0);
            self.nav_active_t
                .start_typed(1.0, hints, AnimType::DefaultEffects);
        }
        self.route = route;
        self.copy_status = None;
        self.doctor_status = None;
        self.system_status = None;
        self.system_manual_cmd = None;
        self.hovered_log_group = None;
        self.sync_bg_bounds();
    }

    fn collapse_overflow_log_groups(&mut self, opened_key: &str) {
        let groups = logs::build_friendly_groups(
            &self.logs,
            self.logs_group_by,
            [true; 4],
            &self.logs_query,
        );
        let available = (self.window_height - 196.0).max(200.0);
        let header_row_px = 66.0_f32;
        let body_px = |count: usize| -> f32 {
            if count == 0 {
                0.0
            } else {
                (count as f32 * 120.0).min(380.0) + 14.0
            }
        };

        let mut open_others: Vec<(String, f32)> = Vec::new();
        let mut total_px = 0.0_f32;
        for group in &groups {
            total_px += header_row_px;
            let collapsed = self.is_group_collapsed(&group.key, group.default_collapsed);
            if !collapsed {
                let h = body_px(group.items.len());
                total_px += h;
                if group.key != opened_key && !self.pinned_log_groups.contains(&group.key) {
                    open_others.push((group.key.clone(), h));
                }
            }
        }

        open_others.sort_by(|a, b| a.1.total_cmp(&b.1));
        while total_px > available
            && let Some((key, h)) = open_others.pop()
        {
            self.collapsed_overrides.insert(key, true);
            total_px -= h;
        }
    }

    fn begin_system_action(&mut self) -> RecoveryPaths {
        self.system_busy = true;
        self.system_status = None;
        self.system_manual_cmd = None;
        self.paths.clone()
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Noop => {}
            Message::SelectTab(tab) => {
                self.set_route(Route::from(tab));
            }
            Message::OpenRoute(route) => {
                self.set_route(route);
            }
            Message::NavigateBack => {
                if let Some(parent) = self.route.parent() {
                    self.set_route(parent);
                }
            }
            Message::Escape => {
                if self.system_dialog.is_some() {
                    self.system_dialog = None;
                } else if let Some(parent) = self.route.parent() {
                    self.set_route(parent);
                }
            }
            Message::ShortcutTab(tab) => {
                if self.system_dialog.is_none() {
                    self.set_route(Route::from(tab));
                }
            }
            Message::ToggleLogsMode => {
                self.logs_raw = !self.logs_raw;
                self.copy_status = None;
            }
            Message::RefreshLogs => {
                return Task::batch([self.refresh_logs_task(), self.theme_reload_task()]);
            }
            Message::SetLogsGroupBy(group_by) => {
                self.logs_group_by = group_by;
                self.collapsed_overrides.clear();
                self.pinned_log_groups.clear();
                self.hovered_log_group = None;
            }
            Message::SetLogsQuery(query) => {
                self.logs_query = query;
            }
            Message::ToggleLogGroup(key, was_collapsed) => {
                if was_collapsed {
                    self.collapsed_overrides.insert(key.clone(), false);
                    self.collapse_overflow_log_groups(&key);
                } else {
                    self.pinned_log_groups.remove(&key);
                    self.collapsed_overrides.insert(key, true);
                }
            }
            Message::TogglePinLogGroup(key) => {
                if !self.pinned_log_groups.remove(&key) {
                    self.pinned_log_groups.insert(key.clone());
                    self.collapsed_overrides.insert(key.clone(), false);
                    self.collapse_overflow_log_groups(&key);
                }
            }
            Message::EnterLogGroup(key) => {
                self.hovered_log_group = Some(key);
            }
            Message::ExitLogGroup(key) => {
                if self.hovered_log_group.as_deref() == Some(key.as_str()) {
                    self.hovered_log_group = None;
                }
            }
            Message::CopyLog => {
                let filtered = logs::filter_raw_entries(&self.logs, [true; 4], &self.logs_query);
                let text = logs::format_plain_refs(&filtered);
                return Task::perform(
                    async move {
                        actions::copy_to_clipboard(text)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::CopyLogDone,
                );
            }
            Message::CopyLogDone(res) => {
                self.copy_status = Some(match res {
                    Ok(msg) => msg,
                    Err(err) => err,
                });
            }
            Message::RunDoctor => {
                let (req_id, p) = self.begin_doctor_request();
                return Task::perform(
                    async move { doctor::run_scan(&p).await.map_err(|e| e.to_string()) },
                    move |res| Message::DoctorLoaded(req_id, res),
                );
            }
            Message::RunDoctorAutoFix => {
                let dry_run = self.doctor_dry_run;
                let (req_id, p) = self.begin_doctor_request();
                return Task::perform(
                    async move {
                        doctor::run_auto_fix(&p, dry_run)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    move |res| Message::DoctorLoaded(req_id, res),
                );
            }
            Message::RunDoctorFix(id) => {
                let dry_run = self.doctor_dry_run;
                let (req_id, p) = self.begin_doctor_request();
                return Task::perform(
                    async move {
                        doctor::run_fix(&p, &id, dry_run)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    move |res| Message::DoctorLoaded(req_id, res),
                );
            }
            Message::ToggleDoctorDryRun => {
                self.doctor_dry_run = !self.doctor_dry_run;
                self.doctor_status = None;
            }
            Message::OpenDoctorFixUi(kind, target) => match kind.as_str() {
                "open_log" => {
                    self.set_route(Route::Logs);
                }
                "open_folder" | "open_config" => {
                    let res =
                        actions::open_allowed_path(&self.paths, std::path::Path::new(&target));
                    if let Err(err) = res {
                        self.doctor_status = Some(err.to_string());
                    }
                }
                "open_page" => {
                    let page = if target == "updates" {
                        ShellPage::Updates
                    } else {
                        ShellPage::Settings
                    };
                    let p = self.paths.clone();
                    return Task::perform(
                        async move {
                            actions::open_shell_page(&p, page)
                                .await
                                .map_err(|e| e.to_string())
                        },
                        Message::CopyDoctorDone,
                    );
                }
                _ => {}
            },
            Message::ToggleDoctorCheck(id) => {
                let target = if self.expanded_checks.remove(&id) {
                    0.0
                } else {
                    self.expanded_checks.insert(id.clone());
                    1.0
                };
                self.start_chevron_anim(false, id, target);
            }
            Message::ToggleDoctorFix(id) => {
                let target = if self.expanded_fixes.remove(&id) {
                    0.0
                } else {
                    self.expanded_fixes.insert(id.clone());
                    1.0
                };
                self.start_chevron_anim(true, id, target);
            }
            Message::CopyDoctorCommand(cmd) => {
                if !actions::clipboard_available() {
                    self.doctor_status =
                        Some("Clipboard tool not found — install wl-clipboard or xclip".into());
                    return Task::none();
                }
                return Task::perform(
                    async move {
                        actions::copy_to_clipboard(cmd)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::CopyDoctorDone,
                );
            }
            Message::CopyDoctorDone(res) => {
                self.doctor_status = Some(match res {
                    Ok(msg) => msg,
                    Err(err) => err,
                });
            }
            Message::RestartShell => {
                self.pending_restart_verify = true;
                let p = self.begin_system_action();
                return Task::perform(
                    async move { actions::restart_shell(&p).await.map_err(|e| e.to_string()) },
                    Message::SystemActionDone,
                );
            }
            Message::StopShell => {
                self.pending_restart_verify = false;
                let p = self.begin_system_action();
                return Task::perform(
                    async move { actions::stop_shell(&p).await.map_err(|e| e.to_string()) },
                    Message::SystemActionDone,
                );
            }
            Message::TurnPluginsOn => {
                self.pending_restart_verify = true;
                let p = self.begin_system_action();
                return Task::perform(
                    async move {
                        actions::turn_plugins_back_on(&p)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::SystemActionDone,
                );
            }
            Message::LaunchUpdate => {
                self.system_manual_cmd = None;
                self.system_status = Some(match actions::launch_rebuild_terminal(&self.paths) {
                    Ok(RebuildLaunch::Launched(term)) => format!("Opened update in {term}"),
                    Ok(RebuildLaunch::NoTerminal) => {
                        self.system_manual_cmd = Some("caelestia update".into());
                        "No terminal found — run manually:".into()
                    }
                    Err(err) => err.to_string(),
                });
            }
            Message::CopyCrashReport => {
                self.system_manual_cmd = None;
                if !actions::clipboard_available() {
                    self.system_status = Some("Clipboard tool not found — run manually:".into());
                    self.system_manual_cmd = Some("caelestia crash copy".into());
                    return Task::none();
                }
                self.system_busy = true;
                self.system_status = None;
                let p = self.paths.clone();
                return Task::perform(
                    async move {
                        let report = actions::generate_crash_report(&p)
                            .await
                            .map_err(|e| e.to_string())?;
                        actions::copy_to_clipboard(report)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::CrashReportCopied,
                );
            }
            Message::CrashReportCopied(res) => {
                self.system_busy = false;
                match res {
                    Ok(msg) => self.system_status = Some(msg),
                    Err(err) => {
                        self.system_status = Some(err);
                        self.system_manual_cmd = Some("caelestia crash copy".into());
                    }
                }
            }
            Message::SystemNotice(res) => {
                self.system_status = Some(match res {
                    Ok(msg) => msg,
                    Err(err) => err,
                });
            }
            Message::CopySystemCommand(cmd) => {
                self.system_dialog = None;
                if !actions::clipboard_available() {
                    self.system_status = Some("Clipboard tool not found — run manually:".into());
                    self.system_manual_cmd = Some(cmd);
                    return Task::none();
                }
                return Task::perform(
                    async move {
                        actions::copy_to_clipboard(cmd)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::SystemNotice,
                );
            }
            Message::OpenIssueUrl => {
                if let Err(err) = actions::open_issue_url() {
                    self.system_status = Some(err.to_string());
                }
            }
            Message::OpenSystemDialog(dialog) => {
                self.terminal_available = actions::terminal_available();
                self.prepare_anim();
                let hints = self.theme.anim_hints();
                self.modal_closing = false;
                self.modal_scrim = AnimValue::snapped(0.0);
                self.modal_scrim
                    .start_typed(1.0, hints, AnimType::FastEffects);
                self.modal_progress = AnimValue::snapped(0.0);
                self.modal_progress
                    .start_typed(1.0, hints, AnimType::FastSpatial);
                self.system_dialog = Some(dialog);
            }
            Message::CloseSystemDialog => {
                if self.system_dialog.is_some() && !self.modal_closing {
                    let (exit_dur, _) = self.theme.anim_spec(AnimType::FastEffects);
                    if exit_dur <= 0.0 {
                        self.system_dialog = None;
                        self.modal_closing = false;
                    } else {
                        self.prepare_anim();
                        let hints = self.theme.anim_hints();
                        self.modal_closing = true;
                        self.modal_scrim
                            .start_typed(0.0, hints, AnimType::FastEffects);
                        self.modal_progress
                            .start_typed(0.0, hints, AnimType::FastEffects);
                        if !self.modal_scrim.is_active() && !self.modal_progress.is_active() {
                            self.system_dialog = None;
                            self.modal_closing = false;
                        }
                    }
                }
            }
            Message::ConfirmSystemDialog(dialog) => {
                if self.modal_closing {
                    return Task::none();
                }
                self.system_dialog = None;
                self.modal_closing = false;
                self.system_manual_cmd = None;
                match dialog {
                    SystemDialog::Kill => {
                        self.pending_restart_verify = false;
                        let p = self.begin_system_action();
                        return Task::perform(
                            async move { actions::kill_shell(&p).await.map_err(|e| e.to_string()) },
                            Message::SystemActionDone,
                        );
                    }
                    SystemDialog::Reinstall => {
                        if let Some(InstallOrigin::Script {
                            install_path: Some(script),
                            ..
                        }) = &self.install_origin
                        {
                            self.system_status =
                                Some(match actions::launch_script_in_terminal(script) {
                                    Ok(RebuildLaunch::Launched(term)) => {
                                        format!("Opened installer in {term}")
                                    }
                                    Ok(RebuildLaunch::NoTerminal) => {
                                        "No terminal found to run the installer.".into()
                                    }
                                    Err(err) => err.to_string(),
                                });
                        }
                    }
                    SystemDialog::Uninstall => {
                        if let Some(InstallOrigin::Script { uninstall_path, .. }) =
                            &self.install_origin
                        {
                            self.system_status =
                                Some(match actions::launch_script_in_terminal(uninstall_path) {
                                    Ok(RebuildLaunch::Launched(term)) => {
                                        format!("Opened uninstaller in {term}")
                                    }
                                    Ok(RebuildLaunch::NoTerminal) => {
                                        "No terminal found to run the uninstaller.".into()
                                    }
                                    Err(err) => err.to_string(),
                                });
                        }
                    }
                }
            }
            Message::InstallOriginLoaded(origin) => {
                self.install_origin = Some(origin);
            }
            Message::SystemActionDone(res) => {
                self.system_busy = false;
                let ok = res.is_ok();
                self.system_status = Some(match res {
                    Ok(msg) => msg,
                    Err(err) => err,
                });
                self.ledger = ledger::read_ledger(&self.paths);
                let verify = self.pending_restart_verify && ok;
                self.pending_restart_verify = false;
                if verify {
                    // Type=exec restarts return before QML finishes loading; poll after a settle
                    // window so a shell that crashes during startup does not flash green.
                    return Task::batch([
                        self.verify_unit_status_tasks(),
                        self.refresh_logs_task(),
                    ]);
                }
                return Task::batch([self.refresh_unit_status_task(), self.refresh_logs_task()]);
            }
            Message::WindowResized(w, h) => {
                self.window_width = w;
                self.window_height = h;
                self.sync_bg_bounds();
            }
            Message::CheckThemeReload => {
                return self.theme_reload_task();
            }
            Message::ThemeReloaded(stamp, parts) => {
                let (scheme, appearance) = *parts;
                self.theme_stamp = stamp;
                self.theme = UiTheme::from_parts(scheme, appearance);
                if !self.home_badge_color_t.is_active() {
                    self.home_prev_colors = self.displayed_home_colors();
                }
            }
            Message::ShortcutRefresh => {
                if self.system_dialog.is_some() {
                    return Task::none();
                }
                let theme_task = self.theme_reload_task();
                let tab_task = match self.route.top_level() {
                    Tab::Logs => self.refresh_logs_task(),
                    Tab::Doctor if !self.doctor_busy => {
                        let (req_id, p) = self.begin_doctor_request();
                        Task::perform(
                            async move { doctor::run_scan(&p).await.map_err(|e| e.to_string()) },
                            move |res| Message::DoctorLoaded(req_id, res),
                        )
                    }
                    Tab::Home | Tab::System => {
                        self.ledger = ledger::read_ledger(&self.paths);
                        self.refresh_unit_status_task()
                    }
                    Tab::Doctor => Task::none(),
                };
                return Task::batch([theme_task, tab_task]);
            }
            Message::Frame(now) => {
                if let Some(prev) = self.last_frame {
                    let dt = now.duration_since(prev).as_secs_f32().clamp(0.0, 0.1);
                    let motion = self.theme.motion();
                    if self.route.top_level() == Tab::Home
                        && self.is_running()
                        && self.theme.anim_enabled()
                    {
                        let speed = self.theme.anim_speed();
                        self.bg_shapes.step(dt * speed);
                        self.home_shape_phase = (self.home_shape_phase
                            + dt * speed * motion.bg_shape_speed)
                            .rem_euclid(CYCLE_SHAPE_COUNT as f32);
                    }
                    if self.doctor_busy && self.theme.anim_enabled() {
                        let speed = self.theme.anim_speed();
                        self.doctor_spinner_phase = (self.doctor_spinner_phase
                            + dt * speed * motion.spinner_speed)
                            .rem_euclid(1.0);
                    }
                    self.home_badge_scale.tick(dt);
                    self.home_badge_color_t.tick(dt);
                    self.doctor_ring_ratio.tick(dt);
                    tick_chevron_map(&mut self.doctor_check_chevrons, dt);
                    tick_chevron_map(&mut self.doctor_fix_chevrons, dt);
                    let scrim_active = self.modal_scrim.tick(dt);
                    let modal_active = self.modal_progress.tick(dt);
                    if self.modal_closing && !scrim_active && !modal_active {
                        self.system_dialog = None;
                        self.modal_closing = false;
                    }
                    self.page_transition.tick(dt);
                    if !self.nav_active_t.tick(dt) {
                        self.prev_tab = self.route.top_level();
                    }
                }
                self.last_frame = Some(now);
            }
            Message::UnitStatusLoaded(req_id, Ok(status)) => {
                if req_id != self.unit_req_id {
                    return Task::none();
                }
                let prev_colors = self.displayed_home_colors();
                let was_running = self.is_running();
                let first_load = self.unit_status.is_none() && !self.unit_failed;
                let now_running = status.is_running();
                self.ledger = ledger::read_ledger(&self.paths);
                self.unit_status = Some(status);
                self.unit_failed = false;
                if first_load || was_running != now_running {
                    self.trigger_home_badge_anim(prev_colors);
                }
            }
            Message::UnitStatusLoaded(req_id, Err(_)) => {
                if req_id != self.unit_req_id {
                    return Task::none();
                }
                let prev_colors = self.displayed_home_colors();
                let was_running = self.is_running();
                let first_load = self.unit_status.is_none() && !self.unit_failed;
                self.ledger = ledger::read_ledger(&self.paths);
                self.unit_status = None;
                self.unit_failed = true;
                if first_load || was_running {
                    self.trigger_home_badge_anim(prev_colors);
                }
            }
            Message::DoctorLoaded(req_id, Ok(report)) => {
                if req_id != self.doctor_req_id {
                    return Task::none();
                }
                self.doctor_busy = false;
                self.doctor_error = None;
                let fixed = report
                    .actions
                    .iter()
                    .filter(|a| a.changed && !a.dry_run)
                    .count();
                let previews: Vec<&str> = report
                    .actions
                    .iter()
                    .filter(|a| a.dry_run && !a.message.is_empty())
                    .map(|a| a.message.as_str())
                    .collect();
                if !previews.is_empty() {
                    self.doctor_status = Some(format!("Dry run: {}", previews.join(" · ")));
                } else if fixed > 0 {
                    self.doctor_status = Some(if fixed == 1 {
                        "Applied 1 fix".into()
                    } else {
                        format!("Applied {fixed} fixes")
                    });
                } else if let Some(msg) = report
                    .actions
                    .iter()
                    .find(|a| !a.changed && !a.message.is_empty())
                    .map(|a| a.message.clone())
                {
                    self.doctor_status = Some(msg);
                } else if let Some(note) = report.notes.first() {
                    self.doctor_status = Some(note.clone());
                }
                self.doctor = Some(report);
                if let Some(loaded) = &self.doctor {
                    let target = loaded.summary.health_ratio();
                    self.prepare_anim();
                    let hints = self.theme.anim_hints();
                    self.doctor_ring_ratio
                        .start_typed(target, hints, AnimType::DefaultEffects);
                }
            }
            Message::DoctorLoaded(req_id, Err(err)) => {
                if req_id != self.doctor_req_id {
                    return Task::none();
                }
                self.doctor_busy = false;
                if self.doctor.is_some() {
                    self.doctor_status = Some(err);
                } else {
                    self.doctor_error = Some(err);
                }
            }
            Message::LogsLoaded(req_id, Ok(entries)) => {
                if req_id != self.logs_req_id {
                    return Task::none();
                }
                self.log_summary = logs::summarize_logs(&entries);
                self.logs = entries;
                self.logs_loaded = true;
                self.logs_error = None;
            }
            Message::LogsLoaded(req_id, Err(err)) => {
                if req_id != self.logs_req_id {
                    return Task::none();
                }
                self.logs_loaded = true;
                self.logs_error = Some(err);
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let t = &self.theme;
        let motion = t.motion();
        let page_t = self.page_transition.value().clamp(0.0, 1.0);
        let slide = (1.0 - page_t) * motion.page_slide_px;
        let (pad_top, pad_bottom) = if self.page_dir >= 0.0 {
            (slide, 0.0)
        } else {
            (0.0, slide)
        };
        let main_view: Element<'_, Message> = container(self.route.view(self))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: pad_top,
                right: 0.0,
                bottom: pad_bottom,
                left: 0.0,
            })
            .into();

        let pane_bg = t.surface();
        let shell_bg = t.surface_container_low();
        let content_inner: Element<'_, Message> = if page_t < 0.999 {
            let veil = Color {
                a: (1.0 - page_t) * motion.page_veil_alpha,
                ..pane_bg
            };
            stack![
                main_view,
                container(
                    iced::widget::Space::new()
                        .width(Length::Fill)
                        .height(Length::Fill)
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(veil.into()),
                    ..Default::default()
                })
            ]
            .into()
        } else {
            main_view
        };
        let content_pane = container(content_inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .style(move |_| container::Style {
                background: Some(pane_bg.into()),
                border: Border {
                    radius: 16.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        let base = container(
            row![
                sidebar(
                    t,
                    self.route.top_level(),
                    self.prev_tab,
                    self.nav_active_t.value(),
                    self.window_width,
                ),
                container(content_pane)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: PANE_MARGIN,
                        right: PANE_MARGIN,
                        bottom: PANE_MARGIN,
                        left: 0.0,
                    }),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(shell_bg.into()),
            ..Default::default()
        });

        if let Some(dialog) = self.system_dialog {
            stack![base, views::system::confirm_overlay(self, dialog)].into()
        } else {
            base.into()
        }
    }
}

fn tick_chevron_map(map: &mut HashMap<String, AnimValue>, dt: f32) {
    map.retain(|_, anim| anim.tick(dt) || anim.value() > 0.001);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_chevron_map_prunes_settled_collapsed_entries() {
        let mut map = HashMap::new();
        let curve = recovery_core::theme::BezierCurve::new(0.0, 0.0, 1.0, 1.0);
        let mut open = AnimValue::snapped(0.0);
        open.start(1.0, 0.1, curve);
        let mut close = AnimValue::snapped(1.0);
        close.start(0.0, 0.1, curve);
        map.insert("open".into(), open);
        map.insert("close".into(), close);

        tick_chevron_map(&mut map, 0.2);
        assert!(map.contains_key("open"));
        assert!(!map.contains_key("close"));
    }

    #[test]
    fn close_system_dialog_before_first_frame_does_not_stick() {
        let curve = recovery_core::theme::BezierCurve::new(0.0, 0.0, 1.0, 1.0);
        let mut scrim = AnimValue::snapped(0.0);
        let mut progress = AnimValue::snapped(0.0);
        scrim.start(0.0, 0.15, curve);
        progress.start(0.0, 0.15, curve);
        assert!(!scrim.is_active() && !progress.is_active());
    }
}
