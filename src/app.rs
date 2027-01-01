use std::{
    fmt,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};

use chrono::{Local, TimeZone};
use iced::{
    alignment::Vertical,
    widget::{
        button, canvas, checkbox, column, container, pick_list, row, scrollable, stack, text,
        text_input, Row, Space,
    },
    window, Element, Length, Subscription, Task, Theme,
};

use crate::calc::{self, HistoryRow, SeriesPoint, Summary};
use crate::lhm;
use crate::platform::{self, TrayAction};
use crate::sensors::{self, now_ms};
use crate::state::Shared;
use crate::store::{Config, Sample};
use crate::ui::{chart, theme};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg(windows)]
const LHM_DEFAULT_MSG: &str = "LHM belum aktif — watt CPU masih estimasi.";
#[cfg(not(windows))]
const LHM_DEFAULT_MSG: &str = "Sensor CPU belum terbaca — watt CPU masih estimasi.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Monitor,
    History,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Tariff,
    Baseline,
    Tdp,
    Manual,
    Source,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub label: &'static str,
    pub value: Option<f64>,
}

impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label)
    }
}

pub const PRESETS: [Preset; 6] = [
    Preset {
        label: "Custom",
        value: None,
    },
    Preset {
        label: "450 VA subsidi (415)",
        value: Some(415.0),
    },
    Preset {
        label: "900 VA subsidi (605)",
        value: Some(605.0),
    },
    Preset {
        label: "900 VA RTM (1.352)",
        value: Some(1352.0),
    },
    Preset {
        label: "1300–2200 VA (1.444,70)",
        value: Some(1444.7),
    },
    Preset {
        label: "3500 VA+ (1.699,53)",
        value: Some(1699.53),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceMode {
    Auto,
    Manual,
}

impl SourceMode {
    fn as_str(self) -> &'static str {
        match self {
            SourceMode::Auto => "auto",
            SourceMode::Manual => "manual",
        }
    }
    fn from_str(s: &str) -> Self {
        if s == "manual" {
            SourceMode::Manual
        } else {
            SourceMode::Auto
        }
    }
}

impl fmt::Display for SourceMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            #[cfg(windows)]
            SourceMode::Auto => "Auto (LHM → estimasi)",
            #[cfg(not(windows))]
            SourceMode::Auto => "Auto (sensor → estimasi)",
            SourceMode::Manual => "Manual (watt tetap)",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
    fn from_str(s: &str) -> Self {
        match s {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ThemeMode::System => "Sistem",
            ThemeMode::Light => "Terang",
            ThemeMode::Dark => "Gelap",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleInterval(pub u64);

impl fmt::Display for SampleInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} detik", self.0)
    }
}

pub enum WorkerEvent {
    Sample { sample: Sample, lhm: bool },
    LhmDone(Result<(), String>),
    UpdateDone(Result<Option<crate::update::Release>, String>),
    UpdateDownloaded(Result<std::path::PathBuf, String>),
}

#[derive(Clone)]
pub enum Message {
    Tick,
    CloseRequested(window::Id),
    WindowFound(Option<window::Id>),
    Tab(Tab),
    Range(chart::Range),
    Field(Field, String),
    PresetSelected(Preset),
    SourceSelected(SourceMode),
    Save,
    ToggleAutostart(bool),
    ToggleTdpAuto(bool),
    AskReset,
    CancelReset,
    ConfirmReset,
    LhmSetup,
    ThemeSelected(ThemeMode),
    ToggleTheme,
    SampleIntervalSelected(SampleInterval),
    ExportCsv,
    OpenChangelog,
    CloseChangelog,
    KeyEvent(iced::keyboard::Event),
    CheckUpdate,
    InstallUpdate,
    OpenUrl(String),
}

enum UpdateState {
    Checking,
    UpToDate(String),
    Available { release: crate::update::Release },
    Downloading(String),
    Failed(String),
}

struct Form {
    tariff: String,
    baseline: String,
    tdp: String,
    manual: String,
    source: SourceMode,
    tdp_auto: bool,
    msg: String,
    msg_ok: bool,
    invalid: Option<Field>,
}

impl Form {
    fn from_config(cfg: &Config) -> Self {
        Self {
            tariff: dec(cfg.tariff),
            baseline: dec(cfg.baseline_w),
            tdp: dec(cfg.tdp_w),
            manual: dec(cfg.manual_w),
            source: SourceMode::from_str(&cfg.source),
            tdp_auto: cfg.tdp_auto,
            msg: String::new(),
            msg_ok: true,
            invalid: None,
        }
    }

    fn set_values(&mut self, cfg: &Config) {
        self.tariff = dec(cfg.tariff);
        self.baseline = dec(cfg.baseline_w);
        self.tdp = dec(cfg.tdp_w);
        self.manual = dec(cfg.manual_w);
        self.source = SourceMode::from_str(&cfg.source);
        self.tdp_auto = cfg.tdp_auto;
    }
}

fn dec(v: f64) -> String {
    format!("{v}").replace('.', ",")
}

fn parse_num(s: &str) -> f64 {
    let v = s.trim().replace(',', ".");
    if v.is_empty() {
        f64::NAN
    } else {
        v.parse::<f64>().unwrap_or(f64::NAN)
    }
}

fn date_ddmm(date: &str) -> String {
    let p: Vec<&str> = date.split('-').collect();
    if p.len() == 3 {
        format!("{}/{}", p[2], p[1])
    } else {
        date.to_string()
    }
}

fn date_ddmm_yyyy(date: &str) -> String {
    let p: Vec<&str> = date.split('-').collect();
    if p.len() == 3 {
        format!("{}/{}/{}", p[2], p[1], p[0])
    } else {
        date.to_string()
    }
}

fn date_time(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_default()
}

fn tariff_label(v: f64) -> &'static str {
    const MAP: [(f64, &str); 5] = [
        (415.0, "450 VA subsidi"),
        (605.0, "900 VA subsidi"),
        (1352.0, "900 VA RTM"),
        (1444.7, "R-1 1300 VA"),
        (1699.53, "3500 VA+"),
    ];
    MAP.iter()
        .find(|(t, _)| (v - t).abs() < 0.01)
        .map(|(_, l)| *l)
        .unwrap_or("PLN")
}

pub fn spawn_worker(core: Shared, tx: mpsc::Sender<WorkerEvent>) {
    thread::spawn(move || loop {
        let (event, interval) = {
            let mut c = match core.lock() {
                Ok(c) => c,
                Err(_) => break,
            };
            let lhm = c.lhm;
            let interval = c.config.sample_secs.clamp(1, 5);
            let event = c.poll_once().map(|sample| WorkerEvent::Sample {
                sample,
                lhm: lhm || c.lhm,
            });
            (event, interval)
        };
        if let Some(ev) = event {
            if tx.send(ev).is_err() {
                break;
            }
        }
        // Sleep in 100 ms slices so a changed sample interval takes effect
        // immediately instead of waiting out the old interval.
        let interval = Duration::from_secs(interval);
        let mut waited = Duration::ZERO;
        while waited < interval {
            let step = Duration::from_millis(100).min(interval - waited);
            thread::sleep(step);
            waited += step;
            if waited >= interval {
                break;
            }
            let latest = match core.lock() {
                Ok(c) => Duration::from_secs(c.config.sample_secs.clamp(1, 5)),
                Err(_) => break,
            };
            if latest != interval {
                break;
            }
        }
    });
}

pub fn spawn_update_download(tx: mpsc::Sender<WorkerEvent>, release: crate::update::Release) {
    thread::spawn(move || {
        let res = (|| {
            let url = release
                .asset_url
                .ok_or("Rilis tidak menyediakan file update.")?;
            let exe = std::env::current_exe()
                .map_err(|_| "Path aplikasi tidak ditemukan.".to_string())?;
            let name = exe
                .file_name()
                .map(|n| format!("{}.new", n.to_string_lossy()))
                .unwrap_or_else(|| "pc-power-monitor.new".to_string());
            let dest = exe.with_file_name(name);
            crate::update::download(&url, &dest, release.asset_size)?;
            Ok(dest)
        })();
        let _ = tx.send(WorkerEvent::UpdateDownloaded(res));
    });
}

pub fn spawn_update_check(tx: mpsc::Sender<WorkerEvent>) {
    thread::spawn(move || {
        let res = crate::update::check_latest(VERSION);
        let _ = tx.send(WorkerEvent::UpdateDone(res));
    });
}

pub fn spawn_lhm_setup(tx: mpsc::Sender<WorkerEvent>) {
    thread::spawn(move || {
        let res = lhm::run_lhm_setup();
        let final_res = match res {
            Err(e) => Err(e),
            Ok(()) => {
                let mut live = false;
                for _ in 0..10 {
                    thread::sleep(Duration::from_secs(1));
                    if sensors::cpu_sensor_live() {
                        live = true;
                        break;
                    }
                }
                if live {
                    Ok(())
                } else {
                    #[cfg(windows)]
                    {
                        Err("LHM terpasang tapi sensor belum terdeteksi. Cek panduan LHM.".into())
                    }
                    #[cfg(not(windows))]
                    {
                        Err("Sensor belum terbaca. Cek panduan Linux untuk izin RAPL.".into())
                    }
                }
            }
        };
        let _ = tx.send(WorkerEvent::LhmDone(final_res));
    });
}

pub struct App {
    core: Shared,
    rx: Arc<Mutex<mpsc::Receiver<WorkerEvent>>>,
    tx: mpsc::Sender<WorkerEvent>,
    window_id: Option<window::Id>,
    window_visible: bool,
    tab: Tab,
    range: chart::Range,
    config: Config,
    live: Option<Sample>,
    lhm_live: bool,
    lhm_installed: bool,
    lhm_busy: bool,
    lhm_error: bool,
    lhm_msg: String,
    summary: Summary,
    history: Vec<HistoryRow>,
    series: Vec<SeriesPoint>,
    samples_seen: u32,
    form: Form,
    cpu_name: Option<String>,
    tdp_detected: Option<f64>,
    autostart: bool,
    theme_mode: ThemeMode,
    export_msg: Option<String>,
    changelog_open: bool,
    changelog_text: String,
    hidden_ticks: u8,
    reset_confirm: bool,
    update: UpdateState,
    now: i64,
    should_exit: bool,
}

impl App {
    pub fn new(
        core: Shared,
        rx: Arc<Mutex<mpsc::Receiver<WorkerEvent>>>,
        tx: mpsc::Sender<WorkerEvent>,
        hidden_start: bool,
    ) -> Self {
        let now = now_ms();
        let (config, summary, history, series, cpu_name, tdp_detected) = {
            let c = core.lock().unwrap();
            let config = c.config.clone();
            let summary = calc::summarize(&c.samples, config.tariff, now);
            let history = calc::history_by_day(&c.samples, config.tariff, 90);
            let series = calc::series_24h(&c.samples, now);
            (
                config,
                summary,
                history,
                series,
                c.cpu_name.clone(),
                c.tdp_detected,
            )
        };
        spawn_update_check(tx.clone());
        let theme_mode = ThemeMode::from_str(&config.theme);
        theme::set_dark(platform::resolve_dark(theme_mode.as_str()));
        Self {
            core,
            rx,
            tx,
            window_id: None,
            window_visible: !hidden_start,
            tab: Tab::Monitor,
            range: chart::Range::Day,
            form: Form::from_config(&config),
            cpu_name,
            tdp_detected,
            config,
            live: None,
            lhm_live: false,
            lhm_installed: lhm::lhm_installed(),
            lhm_busy: false,
            lhm_error: false,
            lhm_msg: LHM_DEFAULT_MSG.to_string(),
            summary,
            history,
            series,
            samples_seen: 0,
            autostart: platform::autostart_enabled(),
            theme_mode,
            export_msg: None,
            changelog_open: false,
            changelog_text: crate::changelog::for_version(VERSION),
            hidden_ticks: 0,
            reset_confirm: false,
            update: UpdateState::Checking,
            should_exit: false,
            now,
        }
    }

    pub fn boot() -> Task<Message> {
        window::latest().map(Message::WindowFound)
    }

    pub fn theme(&self) -> Theme {
        theme::app_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(500)).map(|_| Message::Tick),
            window::close_requests().map(Message::CloseRequested),
            iced::keyboard::listen().map(Message::KeyEvent),
        ])
    }

    fn refresh_derived(&mut self) {
        self.now = now_ms();
        let c = self.core.lock().unwrap();
        self.summary = calc::summarize(&c.samples, self.config.tariff, self.now);
        self.history = calc::history_by_day(&c.samples, self.config.tariff, 90);
        self.series = match self.range {
            chart::Range::Day => calc::series_24h(&c.samples, self.now),
            chart::Range::Week => calc::series_7d(&c.samples, self.now),
        };
    }

    fn handle_worker_event(&mut self, ev: WorkerEvent) {
        match ev {
            WorkerEvent::Sample { sample, lhm } => {
                self.live = Some(sample.clone());
                self.lhm_live = lhm;
                if lhm && self.config.source == "auto" {
                    self.lhm_busy = false;
                    self.lhm_error = false;
                    self.lhm_msg = LHM_DEFAULT_MSG.to_string();
                }
                self.lhm_installed = lhm::lhm_installed();
                let tip = format!(
                    "PC Power Monitor — {} W",
                    calc::format_number(sample.w.round(), 0)
                );
                platform::set_tray_tooltip(&tip);
                self.samples_seen = self.samples_seen.wrapping_add(1);
                if self.samples_seen == 1 || self.samples_seen.is_multiple_of(5) {
                    self.refresh_derived();
                }
            }
            WorkerEvent::LhmDone(res) => {
                self.lhm_busy = false;
                match res {
                    Ok(()) => {
                        self.lhm_error = false;
                        #[cfg(windows)]
                        {
                            self.lhm_msg = "LHM aktif. Menunggu data sensor…".to_string();
                        }
                        #[cfg(not(windows))]
                        {
                            self.lhm_msg = "Sensor aktif. Menunggu data sensor…".to_string();
                        }
                        self.lhm_installed = lhm::lhm_installed();
                        self.refresh_derived();
                    }
                    Err(e) => {
                        self.lhm_error = true;
                        self.lhm_msg = e;
                        self.lhm_installed = lhm::lhm_installed();
                    }
                }
            }
            WorkerEvent::UpdateDone(res) => {
                self.update = match res {
                    Ok(Some(release)) => UpdateState::Available { release },
                    Ok(None) => UpdateState::UpToDate(VERSION.to_string()),
                    Err(e) => UpdateState::Failed(e),
                };
            }
            WorkerEvent::UpdateDownloaded(res) => {
                let result = res.and_then(|new| {
                    let exe = std::env::current_exe()
                        .map_err(|_| "Path aplikasi tidak ditemukan.".to_string())?;
                    crate::update::apply_update(&exe, &new)
                });
                match result {
                    Ok(exe) => {
                        if platform::spawn_updated(&exe.to_string_lossy()) {
                            self.should_exit = true;
                        } else {
                            self.update =
                                UpdateState::Failed("Gagal menjalankan versi baru.".into());
                        }
                    }
                    Err(e) => self.update = UpdateState::Failed(e),
                }
            }
        }
    }

    fn hide_window(&mut self) -> Task<Message> {
        self.window_visible = false;
        self.hidden_ticks = 0;
        match self.window_id {
            Some(id) => window::set_mode(id, window::Mode::Hidden),
            None => Task::none(),
        }
    }

    fn show_window(&mut self) -> Task<Message> {
        self.window_visible = true;
        self.hidden_ticks = 0;
        match self.window_id {
            Some(id) => Task::batch([
                window::set_mode(id, window::Mode::Windowed),
                window::gain_focus(id),
            ]),
            None => Task::none(),
        }
    }

    fn save_form(&mut self) {
        let tdp_w = if self.form.tdp_auto {
            self.tdp_detected
                .unwrap_or_else(|| parse_num(&self.form.tdp))
        } else {
            parse_num(&self.form.tdp)
        };
        let cfg = Config {
            tariff: parse_num(&self.form.tariff),
            baseline_w: parse_num(&self.form.baseline),
            tdp_w,
            source: self.form.source.as_str().to_string(),
            manual_w: parse_num(&self.form.manual),
            tdp_auto: self.form.tdp_auto,
            theme: self.config.theme.clone(),
            sample_secs: self.config.sample_secs,
        };
        let result = {
            let mut c = self.core.lock().unwrap();
            c.save_config(cfg.clone())
        };
        match result {
            Ok(()) => {
                self.config = cfg.clone();
                self.form.set_values(&cfg);
                self.form.invalid = None;
                self.form.msg_ok = true;
                self.form.msg = "Pengaturan tersimpan.".to_string();
                self.lhm_busy = false;
                self.lhm_error = false;
                self.lhm_msg = LHM_DEFAULT_MSG.to_string();
                self.refresh_derived();
            }
            Err(err) => {
                let (field, display) = map_config_error(&err);
                self.form.invalid = field;
                self.form.msg_ok = false;
                self.form.msg = display;
            }
        }
    }

    fn apply_theme(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        theme::set_dark(platform::resolve_dark(mode.as_str()));
        let mut cfg = self.config.clone();
        cfg.theme = mode.as_str().to_string();
        let mut c = self.core.lock().unwrap();
        if c.save_config(cfg.clone()).is_ok() {
            self.config = cfg;
        }
    }

    fn export_csv(&mut self) {
        if self.history.is_empty() {
            self.export_msg = Some("Belum ada riwayat untuk diekspor.".to_string());
            return;
        }
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(std::path::PathBuf::from);
        let Some(home) = home else {
            self.export_msg = Some("Folder home tidak ditemukan.".to_string());
            return;
        };
        let downloads = home.join("Downloads");
        let dir = if downloads.is_dir() { downloads } else { home };
        let name = format!(
            "pc-power-monitor-riwayat-{}.csv",
            Local::now().format("%Y%m%d-%H%M%S")
        );
        let path = dir.join(&name);
        self.export_msg = None;
        match std::fs::write(&path, calc::history_csv(&self.history)) {
            Ok(()) => {
                self.export_msg = Some(format!("Tersimpan: {}", path.display()));
            }
            Err(e) => {
                self.export_msg = Some(format!("Gagal ekspor: {e}"));
            }
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.now = now_ms();
                self.lhm_installed = lhm::lhm_installed();
                let events: Vec<WorkerEvent> = {
                    let rx = self.rx.lock().unwrap();
                    rx.try_iter().collect()
                };
                for ev in events {
                    self.handle_worker_event(ev);
                }
                if self.should_exit {
                    return iced::exit();
                }
                if let Some(action) = platform::drain_tray_events().into_iter().next() {
                    match action {
                        TrayAction::Toggle => {
                            return if self.window_visible {
                                self.hide_window()
                            } else {
                                self.show_window()
                            };
                        }
                        TrayAction::Show => return self.show_window(),
                        TrayAction::Quit => return iced::exit(),
                    }
                }
                // Autostart on a tray host that never appears (or is late):
                // show the window after a 5 s grace period so the process is
                // never invisible with no way back.
                if !self.window_visible {
                    self.hidden_ticks = self.hidden_ticks.saturating_add(1);
                    if self.hidden_ticks >= 10 && !platform::tray_available() {
                        return self.show_window();
                    }
                }
                Task::none()
            }
            Message::CloseRequested(id) => {
                self.window_id = Some(id);
                if platform::tray_available() {
                    self.hide_window()
                } else {
                    iced::exit()
                }
            }
            Message::WindowFound(id) => {
                self.window_id = id;
                Task::none()
            }
            Message::Tab(tab) => {
                self.tab = tab;
                self.export_msg = None;
                Task::none()
            }
            Message::Range(range) => {
                self.range = range;
                self.refresh_derived();
                Task::none()
            }
            Message::Field(field, value) => {
                match field {
                    Field::Tariff => self.form.tariff = value,
                    Field::Baseline => self.form.baseline = value,
                    Field::Tdp => self.form.tdp = value,
                    Field::Manual => self.form.manual = value,
                    Field::Source => {}
                }
                if self.form.invalid == Some(field) {
                    self.form.invalid = None;
                }
                Task::none()
            }
            Message::PresetSelected(preset) => {
                if let Some(v) = preset.value {
                    self.form.tariff = dec(v);
                    if self.form.invalid == Some(Field::Tariff) {
                        self.form.invalid = None;
                    }
                }
                Task::none()
            }
            Message::SourceSelected(source) => {
                self.form.source = source;
                Task::none()
            }
            Message::Save => {
                self.save_form();
                Task::none()
            }
            Message::ToggleAutostart(enabled) => {
                self.autostart = platform::set_autostart(enabled);
                Task::none()
            }
            Message::ToggleTdpAuto(enabled) => {
                self.form.tdp_auto = enabled;
                if enabled {
                    if let Some(v) = self.tdp_detected {
                        self.form.tdp = dec(v);
                    }
                }
                Task::none()
            }
            Message::AskReset => {
                self.reset_confirm = true;
                Task::none()
            }
            Message::CancelReset => {
                self.reset_confirm = false;
                Task::none()
            }
            Message::ConfirmReset => {
                self.reset_confirm = false;
                {
                    let mut c = self.core.lock().unwrap();
                    c.clear_history();
                }
                self.refresh_derived();
                Task::none()
            }
            Message::LhmSetup => {
                if !self.lhm_busy {
                    #[cfg(windows)]
                    let installing = !self.lhm_installed;
                    self.lhm_busy = true;
                    self.lhm_error = false;
                    #[cfg(windows)]
                    {
                        self.lhm_msg = format!(
                            "{} setujui prompt admin.",
                            if installing {
                                "Memasang LHM…"
                            } else {
                                "Menyiapkan LHM…"
                            }
                        );
                    }
                    #[cfg(not(windows))]
                    {
                        self.lhm_msg = "Mengatur izin sensor… setujui prompt admin.".to_string();
                    }
                    spawn_lhm_setup(self.tx.clone());
                }
                Task::none()
            }
            Message::ThemeSelected(mode) => {
                self.apply_theme(mode);
                Task::none()
            }
            Message::ToggleTheme => {
                let next = if theme::is_dark() {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                };
                self.apply_theme(next);
                Task::none()
            }
            Message::SampleIntervalSelected(interval) => {
                let mut cfg = self.config.clone();
                cfg.sample_secs = interval.0;
                let mut c = self.core.lock().unwrap();
                if c.save_config(cfg.clone()).is_ok() {
                    self.config = cfg;
                }
                Task::none()
            }
            Message::ExportCsv => {
                self.export_csv();
                Task::none()
            }
            Message::OpenChangelog => {
                self.changelog_open = true;
                Task::none()
            }
            Message::CloseChangelog => {
                self.changelog_open = false;
                Task::none()
            }
            Message::KeyEvent(event) => {
                if let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event {
                    if modifiers.control() || modifiers.command() {
                        if let iced::keyboard::Key::Character(c) = key.as_ref() {
                            match c {
                                "1" => self.tab = Tab::Monitor,
                                "2" => self.tab = Tab::History,
                                "3" => self.tab = Tab::Settings,
                                "d" | "D" => {
                                    let next = if theme::is_dark() {
                                        ThemeMode::Light
                                    } else {
                                        ThemeMode::Dark
                                    };
                                    self.apply_theme(next);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::CheckUpdate => {
                if !matches!(self.update, UpdateState::Checking) {
                    self.update = UpdateState::Checking;
                    spawn_update_check(self.tx.clone());
                }
                Task::none()
            }
            Message::InstallUpdate => {
                let release = match &self.update {
                    UpdateState::Available { release } => Some(release.clone()),
                    _ => None,
                };
                if let Some(release) = release {
                    if release.asset_url.is_some() {
                        self.update = UpdateState::Downloading(release.version.clone());
                        spawn_update_download(self.tx.clone(), release);
                    } else {
                        platform::open_url(&release.page_url);
                    }
                }
                Task::none()
            }
            Message::OpenUrl(url) => {
                platform::open_url(&url);
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = match self.tab {
            Tab::Monitor => self.view_monitor(),
            Tab::History => self.view_history(),
            Tab::Settings => self.view_settings(),
        };
        let root = column![
            self.view_topbar(),
            container(Space::new())
                .height(4)
                .width(Length::Fill)
                .style(theme::red_bar),
            container(content).width(Length::Fill).height(Length::Fill),
            self.view_footer(),
        ];
        let main: Element<'_, Message> = container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(theme::bg().into()),
                text_color: Some(theme::ink()),
                ..Default::default()
            })
            .into();
        if self.changelog_open {
            stack![main, self.view_changelog_modal()].into()
        } else {
            main
        }
    }

    fn view_changelog_modal(&self) -> Element<'_, Message> {
        let panel = container(
            column![
                row![
                    text(format!("APA YANG BARU · v{VERSION}"))
                        .size(16)
                        .font(theme::display())
                        .color(theme::blue()),
                    Space::new().width(Length::Fill),
                    button(text("TUTUP").size(10).font(theme::mono()))
                        .padding([6, 10])
                        .style(theme::btn_ghost)
                        .on_press(Message::CloseChangelog),
                ]
                .align_y(Vertical::Center),
                crate::ui::dashed::<Message>(theme::ink(), 2.0)
                    .width(Length::Fill)
                    .height(2),
                scrollable(
                    text(self.changelog_text.clone())
                        .size(12)
                        .font(theme::mono())
                        .color(theme::ink()),
                )
                .height(Length::Fill),
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(620)
        .max_height(520)
        .style(theme::panel);
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_| container::Style {
                background: Some(iced::Color::from_rgba8(0, 0, 0, 0.55).into()),
                ..Default::default()
            })
            .into()
    }

    fn status_label(&self) -> String {
        if self.live.is_none() {
            return "MEMUAT…".to_string();
        }
        if self.config.source == "manual" {
            format!(
                "MANUAL · {} W",
                calc::format_number(self.config.manual_w, 0)
            )
        } else if self.lhm_live {
            #[cfg(windows)]
            {
                "LIVE · SENSOR (LHM)".to_string()
            }
            #[cfg(not(windows))]
            {
                "LIVE · SENSOR CPU".to_string()
            }
        } else {
            #[cfg(windows)]
            {
                "ESTIMASI · LHM TIDAK TERDETEKSI".to_string()
            }
            #[cfg(not(windows))]
            {
                "ESTIMASI · SENSOR TIDAK TERBACA".to_string()
            }
        }
    }

    fn view_topbar(&self) -> Element<'_, Message> {
        let brand = row![
            text("PC POWER MONITOR")
                .size(24)
                .font(theme::display())
                .color(theme::on_accent()),
            text("/ STRUK LISTRIK")
                .size(24)
                .font(theme::heading())
                .color(theme::topbar_soft()),
        ]
        .spacing(8)
        .align_y(Vertical::Center);

        let tab = |name: &'static str, t: Tab, active: bool| {
            button(text(name).size(11).font(theme::mono()))
                .padding([7, 14])
                .style(move |th, st| theme::btn_tab(th, st, active))
                .on_press(Message::Tab(t))
        };

        let tabs = row![
            tab("PANTAU", Tab::Monitor, self.tab == Tab::Monitor),
            tab("RIWAYAT", Tab::History, self.tab == Tab::History),
            tab("PENGATURAN", Tab::Settings, self.tab == Tab::Settings),
        ]
        .spacing(6);

        let mut right = Row::new().spacing(10).align_y(Vertical::Center);
        match &self.update {
            UpdateState::Available { release } => {
                right = right.push(
                    button(
                        text(format!("UPDATE v{}", release.version))
                            .size(10)
                            .font(theme::mono()),
                    )
                    .padding([6, 9])
                    .style(theme::btn_update)
                    .on_press(Message::InstallUpdate),
                );
            }
            UpdateState::Downloading(_) => {
                right = right.push(
                    container(
                        text("MENGUNDUH UPDATE…")
                            .size(10)
                            .font(theme::mono())
                            .color(theme::on_accent()),
                    )
                    .padding([6, 9])
                    .style(theme::pill),
                );
            }
            _ => {}
        }
        right = right.push(
            button(
                text(if theme::is_dark() { "TERANG" } else { "GELAP" })
                    .size(10)
                    .font(theme::mono()),
            )
            .padding([6, 9])
            .style(|th, st| theme::btn_tab(th, st, false))
            .on_press(Message::ToggleTheme),
        );
        right = right.push(
            container(
                text(self.status_label())
                    .size(11)
                    .font(theme::mono())
                    .color(theme::on_accent()),
            )
            .padding([6, 10])
            .style(theme::pill),
        );

        container(
            row![
                brand,
                Space::new().width(12),
                tabs,
                Space::new().width(Length::Fill),
                right
            ]
            .spacing(0)
            .align_y(Vertical::Center),
        )
        .padding([0, 22])
        .height(56)
        .width(Length::Fill)
        .style(theme::topbar)
        .into()
    }

    fn view_footer(&self) -> Element<'_, Message> {
        container(
            row![
                text(if cfg!(windows) {
                    "DATA LOKAL · %APPDATA%\\pc-power-monitor"
                } else {
                    "DATA LOKAL · ~/.local/share/pc-power-monitor"
                })
                .size(10)
                .font(theme::mono())
                .color(theme::muted2()),
                Space::new().width(Length::Fill),
                text(format!("MIT · v{VERSION}"))
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2()),
            ]
            .width(Length::Fill),
        )
        .padding([7, 22])
        .width(Length::Fill)
        .style(theme::footer)
        .into()
    }

    fn view_monitor(&self) -> Element<'_, Message> {
        let left = self.view_receipt();
        let right = column![
            self.view_chart_card(),
            self.view_history_card(),
            self.view_sum_row()
        ]
        .spacing(14)
        .width(Length::Fill)
        .height(Length::Fill);
        container(row![left, right].spacing(16).height(Length::Fill))
            .padding(pad(16.0, 22.0, 18.0, 22.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn receipt_line<'a>(label: String, value: String) -> Element<'a, Message> {
        container(
            row![
                text(label).size(11).font(theme::mono()).color(theme::ink()),
                crate::ui::dots(theme::dim()).width(Length::Fill).height(2),
                text(value)
                    .size(17)
                    .font(theme::heading())
                    .color(theme::ink()),
            ]
            .spacing(6)
            .align_y(Vertical::Bottom)
            .width(Length::Fill),
        )
        .padding([4, 0])
        .width(Length::Fill)
        .into()
    }

    fn view_receipt(&self) -> Element<'_, Message> {
        let manual = self.config.source == "manual";
        let w = self.live.as_ref().map(|s| s.w).unwrap_or(0.0);
        let cpu = self.live.as_ref().and_then(|s| s.cpu);
        let gpu = self.live.as_ref().and_then(|s| s.gpu);
        let tariff = self.config.tariff;

        let numeral = match &self.live {
            Some(_) => calc::format_number(w.round(), 0),
            None => "—".to_string(),
        };
        let per_hour = calc::format_rupiah(w * tariff / 1000.0);
        let per_day = calc::format_rupiah(w * 24.0 * tariff / 1000.0);

        let rhead = container(
            column![
                text("STRUK PEMAKAIAN LISTRIK")
                    .size(26)
                    .font(theme::display())
                    .color(theme::ink())
                    .center(),
                text(format!("PC POWER MONITOR · {}", date_time(self.now)))
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .center(),
            ]
            .spacing(2),
        )
        .padding(pad(0.0, 0.0, 10.0, 0.0));

        let show_warn = !manual && !self.lhm_live;
        let warn: Option<Element<'_, Message>> = if show_warn {
            #[cfg(windows)]
            let installing = !self.lhm_installed;
            #[cfg(windows)]
            let btn_label = if self.lhm_busy {
                if installing {
                    "MEMASANG…"
                } else {
                    "MENYIAPKAN…"
                }
            } else if self.lhm_installed {
                "NYALAKAN LHM"
            } else {
                "PASANG LHM"
            };
            #[cfg(not(windows))]
            let btn_label = if self.lhm_busy {
                "MENGATUR…"
            } else {
                "IZINKAN SENSOR"
            };
            let msg = if self.lhm_busy || self.lhm_error {
                self.lhm_msg.clone()
            } else if cfg!(not(windows)) && !self.lhm_installed {
                "Sensor daya CPU tidak ditemukan — watt CPU estimasi beban × TDP.".to_string()
            } else {
                "Watt CPU masih estimasi beban × TDP.".to_string()
            };
            let show_btn = cfg!(windows) || self.lhm_installed;
            let btn: Element<'_, Message> = if show_btn {
                button(text(btn_label).size(10).font(theme::mono()))
                    .padding([5, 8])
                    .style(theme::btn_red)
                    .on_press_maybe((!self.lhm_busy).then_some(Message::LhmSetup))
                    .into()
            } else {
                Space::new().width(0).into()
            };
            Some(
                container(
                    container(
                        row![
                            text(msg)
                                .size(10)
                                .font(theme::mono())
                                .color(theme::warn_text())
                                .width(Length::Fill),
                            btn
                        ]
                        .spacing(8)
                        .align_y(Vertical::Center),
                    )
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(theme::warn),
                )
                .padding(pad(10.0, 0.0, 0.0, 0.0))
                .into(),
            )
        } else {
            None
        };

        let hero_num = container(
            row![
                text(numeral)
                    .size(98)
                    .font(theme::display())
                    .color(theme::ink()),
                text("W")
                    .size(98)
                    .font(theme::display())
                    .color(theme::blue()),
            ]
            .spacing(8)
            .align_y(Vertical::Bottom),
        )
        .center_x(Length::Fill);

        let hero = container(
            column![
                text("DAYA SAAT INI")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .center(),
                hero_num,
                text(format!("{per_hour} / jam · {per_day} / hari"))
                    .size(26)
                    .font(theme::display())
                    .color(theme::red())
                    .center(),
            ]
            .spacing(0),
        )
        .padding(pad(16.0, 0.0, 12.0, 0.0));

        let breakdown_val = |v: Option<f64>| match v {
            Some(x) if !manual => format!("{} W", calc::format_number(x, 1)),
            _ => "—".to_string(),
        };
        let cpu_label = if manual {
            "CPU"
        } else if self.lhm_live {
            if cfg!(windows) {
                "CPU (LHM)"
            } else {
                "CPU (sensor)"
            }
        } else {
            "CPU (estimasi)"
        };
        let lines = column![
            Self::receipt_line(cpu_label.to_string(), breakdown_val(cpu)),
            Self::receipt_line(
                if cfg!(windows) {
                    "GPU (nvidia-smi)"
                } else {
                    "GPU"
                }
                .to_string(),
                breakdown_val(gpu),
            ),
            Self::receipt_line(
                "Baseline komponen".to_string(),
                breakdown_val(Some(self.config.baseline_w))
            ),
            Self::receipt_line(
                format!("Tarif {}", tariff_label(tariff)),
                calc::format_rupiah(tariff)
            ),
        ]
        .padding(pad(8.0, 0.0, 8.0, 0.0));

        let s = &self.summary;
        let avg_peak = if s.avg_w > 0.0 {
            format!(
                "{} W / {} W",
                calc::format_number(s.avg_w.round(), 0),
                calc::format_number(s.max_w.round(), 0)
            )
        } else {
            "—".to_string()
        };
        let total_row = |label: String, value: String| -> Element<'_, Message> {
            row![
                text(label).size(11).font(theme::mono()).color(theme::ink()),
                Space::new().width(Length::Fill),
                text(value)
                    .size(18)
                    .font(theme::heading())
                    .color(theme::ink()),
            ]
            .width(Length::Fill)
            .into()
        };
        let totals = column![
            total_row(
                format!("Hari ini · {} kWh", calc::format_number(s.today_kwh, 3)),
                calc::format_rupiah(s.today_cost),
            ),
            total_row(
                format!("Bulan ini · {} kWh", calc::format_number(s.month_kwh, 3)),
                calc::format_rupiah(s.month_cost),
            ),
            container(Space::new())
                .height(1)
                .width(Length::Fill)
                .style(|_| container::Style {
                    background: Some(theme::ink().into()),
                    ..Default::default()
                }),
            row![
                text("Rata-rata / puncak")
                    .size(11)
                    .font(theme::mono())
                    .color(theme::ink()),
                Space::new().width(Length::Fill),
                text(avg_peak)
                    .size(22)
                    .font(theme::display())
                    .color(theme::blue()),
            ]
            .width(Length::Fill),
        ]
        .spacing(4)
        .padding(pad(9.0, 0.0, 0.0, 0.0));

        let mut body = column![
            rhead,
            crate::ui::dashed::<Message>(theme::ink(), 2.0)
                .width(Length::Fill)
                .height(2)
        ];
        if let Some(w) = warn {
            body = body.push(w);
        }
        body = body
            .push(hero)
            .push(
                crate::ui::dashed::<Message>(theme::ink(), 1.0)
                    .width(Length::Fill)
                    .height(1),
            )
            .push(lines)
            .push(
                crate::ui::dashed::<Message>(theme::ink(), 2.0)
                    .width(Length::Fill)
                    .height(2),
            )
            .push(totals)
            .push(Space::new().height(Length::Fill))
            .push(
                crate::ui::dashed::<Message>(theme::ink(), 2.0)
                    .width(Length::Fill)
                    .height(2),
            )
            .push(
                text("TERIMA KASIH · DATA TERSIMPAN LOKAL · MIT")
                    .size(9)
                    .font(theme::mono())
                    .color(theme::muted2())
                    .center(),
            )
            .push(Space::new().height(8));

        container(
            column![
                crate::ui::scallop::<Message>(true)
                    .width(Length::Fill)
                    .height(5),
                container(body)
                    .padding(pad(14.0, 20.0, 4.0, 20.0))
                    .width(Length::Fill)
                    .height(Length::Fill),
                crate::ui::scallop::<Message>(false)
                    .width(Length::Fill)
                    .height(5),
            ]
            .height(Length::Fill),
        )
        .width(392)
        .height(Length::Fill)
        .style(theme::paper)
        .into()
    }

    fn view_chart_card(&self) -> Element<'_, Message> {
        let seg = |label: &'static str, r: chart::Range, active: bool| {
            button(text(label).size(10).font(theme::mono()))
                .padding([5, 11])
                .style(move |th, st| theme::btn_seg(th, st, active))
                .on_press(Message::Range(r))
        };
        let header = row![
            text(format!("DAYA {}", self.range.label()))
                .size(22)
                .font(theme::display())
                .color(theme::blue()),
            Space::new().width(Length::Fill),
            container(row![
                seg("24 JAM", chart::Range::Day, self.range == chart::Range::Day),
                seg(
                    "7 HARI",
                    chart::Range::Week,
                    self.range == chart::Range::Week
                ),
            ])
            .style(theme::seg_box),
        ]
        .align_y(Vertical::Center);

        let chart = canvas(chart::ChartProgram {
            points: &self.series,
            range: self.range,
            now: self.now,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        container(column![header, chart].spacing(8))
            .padding(pad(14.0, 16.0, 8.0, 16.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::panel)
            .into()
    }

    fn view_history_card(&self) -> Element<'_, Message> {
        let mut col = column![text("RIWAYAT HARIAN")
            .size(18)
            .font(theme::display())
            .color(theme::blue())]
        .spacing(0);
        if self.history.is_empty() {
            col = col.push(
                text(format!(
                        "Belum ada data harian. Pemakaian tercatat otomatis tiap {} detik dan disimpan 90 hari.",
                        self.config.sample_secs
                    ))
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2()),
            );
        } else {
            for (i, r) in self.history.iter().take(3).enumerate() {
                if i > 0 {
                    col = col.push(
                        crate::ui::dashed_custom::<Message>(theme::dim(), 1.0, 1.0, 2.0)
                            .width(Length::Fill)
                            .height(1),
                    );
                }
                col = col.push(
                    container(
                        row![
                            text(date_ddmm(&r.date))
                                .size(11)
                                .font(theme::mono())
                                .color(theme::muted3())
                                .width(70),
                            text(format!(
                                "{} kWh · {} W rata-rata",
                                calc::format_number(r.kwh, 2),
                                calc::format_number(r.avg_w.round(), 0)
                            ))
                            .size(11)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(Length::Fill),
                            text(calc::format_rupiah(r.cost))
                                .size(16)
                                .font(theme::heading())
                                .color(theme::red()),
                        ]
                        .spacing(8)
                        .align_y(Vertical::Center)
                        .width(Length::Fill),
                    )
                    .padding([6, 0])
                    .width(Length::Fill),
                );
            }
        }
        container(col)
            .padding([12, 16])
            .width(Length::Fill)
            .style(theme::panel)
            .into()
    }

    fn view_sum_row(&self) -> Element<'_, Message> {
        let s = &self.summary;
        let peak = if s.max_w > 0.0 {
            format!("{} W", calc::format_number(s.max_w.round(), 0))
        } else {
            "—".to_string()
        };
        let card =
            |label: &'static str, value: String, color: iced::Color| -> Element<'_, Message> {
                container(
                    column![
                        text(label)
                            .size(9)
                            .font(theme::mono())
                            .color(theme::muted()),
                        text(value).size(24).font(theme::display()).color(color),
                    ]
                    .spacing(2),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::panel)
                .into()
            };
        row![
            card("HARI INI", calc::format_rupiah(s.today_cost), theme::blue()),
            card("BULAN INI", calc::format_rupiah(s.month_cost), theme::ink()),
            card("PUNCAK", peak, theme::red()),
        ]
        .spacing(10)
        .width(Length::Fill)
        .into()
    }

    fn view_history(&self) -> Element<'_, Message> {
        let total = self.history.len();
        let mut col = column![
            row![
                text("RIWAYAT HARIAN · 90 HARI")
                    .size(22)
                    .font(theme::display())
                    .color(theme::blue()),
                Space::new().width(Length::Fill),
                text(format!("{total} hari tercatat"))
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted()),
                button(text("EKSPOR CSV").size(10).font(theme::mono()))
                    .padding([6, 10])
                    .style(theme::btn_ghost)
                    .on_press(Message::ExportCsv),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
            crate::ui::dashed::<Message>(theme::ink(), 2.0)
                .width(Length::Fill)
                .height(2),
            row![
                text("TANGGAL")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .width(120),
                text("kWh")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .width(Length::Fill),
                text("BIAYA")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .width(Length::Fill),
                text("RATA-RATA")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .width(120),
                text("PUNCAK")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted())
                    .width(120),
            ]
            .padding([8, 0]),
        ]
        .spacing(0);

        if self.history.is_empty() {
            col = col.push(Space::new().height(14)).push(
                text(format!(
                        "Belum ada data harian. Pemakaian tercatat otomatis tiap {} detik dan disimpan 90 hari.",
                        self.config.sample_secs
                    ))
                    .size(12)
                    .font(theme::mono())
                    .color(theme::muted2()),
            );
        } else {
            for (i, r) in self.history.iter().enumerate() {
                if i > 0 {
                    col = col.push(
                        crate::ui::dashed_custom::<Message>(theme::dim(), 1.0, 1.0, 2.0)
                            .width(Length::Fill)
                            .height(1),
                    );
                }
                col = col.push(
                    row![
                        text(date_ddmm_yyyy(&r.date))
                            .size(11)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(120),
                        text(calc::format_number(r.kwh, 3))
                            .size(11)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(Length::Fill),
                        text(calc::format_rupiah(r.cost))
                            .size(16)
                            .font(theme::heading())
                            .color(theme::red())
                            .width(Length::Fill),
                        text(format!("{} W", calc::format_number(r.avg_w.round(), 0)))
                            .size(11)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(120),
                        text(format!("{} W", calc::format_number(r.max_w.round(), 0)))
                            .size(11)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(120),
                    ]
                    .align_y(Vertical::Center)
                    .padding([7, 0]),
                );
            }
        }

        if let Some(msg) = &self.export_msg {
            col = col.push(
                text(msg.clone())
                    .size(11)
                    .font(theme::mono())
                    .color(theme::blue())
                    .width(Length::Fill),
            );
        }
        scrollable(container(container(col).padding(16).style(theme::panel)).padding([14, 22]))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(14).max_width(900);

        if let UpdateState::Available { release } = &self.update {
            let mut actions = row![].spacing(8).align_y(Vertical::Center);
            if release.asset_url.is_some() {
                actions = actions.push(
                    button(text("PASANG UPDATE").size(10).font(theme::mono()))
                        .padding([6, 10])
                        .style(theme::btn_red)
                        .on_press(Message::InstallUpdate),
                );
            }
            actions = actions.push(
                button(text("HALAMAN RILIS").size(10).font(theme::mono()))
                    .padding([6, 10])
                    .style(theme::btn_ghost)
                    .on_press(Message::OpenUrl(release.page_url.clone())),
            );
            col = col.push(
                container(
                    row![
                        text(format!("VERSI BARU TERSEDIA · v{}", release.version))
                            .size(12)
                            .font(theme::mono())
                            .color(theme::warn_text()),
                        Space::new().width(Length::Fill),
                        actions,
                    ]
                    .align_y(Vertical::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::warn),
            );
        }

        if self.reset_confirm {
            col = col.push(
                container(
                    row![
                        text("Hapus semua history pemakaian? Pengaturan tetap disimpan.")
                            .size(12)
                            .font(theme::mono())
                            .color(theme::ink())
                            .width(Length::Fill),
                        button(text("BATAL").size(10).font(theme::mono()))
                            .padding([6, 10])
                            .style(theme::btn_ghost)
                            .on_press(Message::CancelReset),
                        button(text("HAPUS").size(10).font(theme::mono()))
                            .padding([6, 10])
                            .style(theme::btn_red)
                            .on_press(Message::ConfirmReset),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                )
                .padding(12)
                .width(Length::Fill)
                .style(|_| container::Style {
                    background: Some(theme::surface().into()),
                    border: iced::Border::default().color(theme::red()).width(1.0),
                    text_color: Some(theme::ink()),
                    ..Default::default()
                }),
            );
        }

        let selected_preset = {
            let parsed = parse_num(&self.form.tariff);
            PRESETS
                .iter()
                .copied()
                .find(|p| p.value.map(|v| v == parsed).unwrap_or(false))
                .or_else(|| PRESETS.first().copied())
        };
        let tariff_field = field(
            "Tarif (Rp / kWh)",
            text_input("1444,7", &self.form.tariff)
                .font(theme::mono())
                .size(13)
                .padding(8)
                .style(move |th, st| theme::input(th, st, self.form.invalid == Some(Field::Tariff)))
                .on_input(|v| Message::Field(Field::Tariff, v)),
        );
        let preset_field = field(
            "Golongan PLN",
            pick_list(PRESETS.to_vec(), selected_preset, Message::PresetSelected)
                .font(theme::mono())
                .text_size(13)
                .padding(8)
                .width(Length::Fill)
                .style(theme::pick)
                .menu_style(theme::pick_menu),
        );
        let baseline_field = field(
            "Baseline komponen (W)",
            text_input("50", &self.form.baseline)
                .font(theme::mono())
                .size(13)
                .padding(8)
                .style(move |th, st| {
                    theme::input(th, st, self.form.invalid == Some(Field::Baseline))
                })
                .on_input(|v| Message::Field(Field::Baseline, v)),
        );
        let tdp_auto = self.form.tdp_auto;
        let tdp_field = field(
            "TDP CPU (W)",
            text_input("65", &self.form.tdp)
                .font(theme::mono())
                .size(13)
                .padding(8)
                .style(move |th, st| theme::input(th, st, self.form.invalid == Some(Field::Tdp)))
                .on_input_maybe((!tdp_auto).then_some(|v: String| Message::Field(Field::Tdp, v))),
        );
        let tdp_hint = if tdp_auto {
            match (self.tdp_detected, &self.cpu_name) {
                (Some(w), Some(name)) => {
                    format!("Terdeteksi: {name} → {} W.", calc::format_number(w, 0))
                }
                (Some(w), None) => format!("Terdeteksi: {} W.", calc::format_number(w, 0)),
                _ => "CPU tidak dikenali — pakai nilai manual.".to_string(),
            }
        } else {
            "Deteksi otomatis mati — isi TDP manual.".to_string()
        };
        let tdp_auto_box = checkbox(self.form.tdp_auto)
            .label("Deteksi TDP otomatis dari nama CPU")
            .on_toggle(Message::ToggleTdpAuto)
            .size(16)
            .text_size(12)
            .font(theme::mono())
            .style(theme::checkbox_style);
        let theme_field = field(
            "Tema",
            pick_list(
                vec![ThemeMode::System, ThemeMode::Light, ThemeMode::Dark],
                Some(self.theme_mode),
                Message::ThemeSelected,
            )
            .font(theme::mono())
            .text_size(13)
            .padding(8)
            .width(Length::Fill)
            .style(theme::pick)
            .menu_style(theme::pick_menu),
        );
        let interval_field = field(
            "Interval sampel",
            pick_list(
                vec![SampleInterval(1), SampleInterval(2), SampleInterval(5)],
                Some(SampleInterval(self.config.sample_secs)),
                Message::SampleIntervalSelected,
            )
            .font(theme::mono())
            .text_size(13)
            .padding(8)
            .width(Length::Fill)
            .style(theme::pick)
            .menu_style(theme::pick_menu),
        );
        col = col.push(card_section(
            "TAMPILAN & SAMPEL",
            column![
                row![theme_field, interval_field].spacing(12),
                text("Tema Sistem mengikuti mode gelap/terang OS. Tombol GELAP/TERANG di bar atas dan Ctrl+D mengganti tema seketika. Interval sampel yang lebih rapat memberi grafik lebih halus dengan file history lebih besar. Pintasan: Ctrl+1 Pantau, Ctrl+2 Riwayat, Ctrl+3 Pengaturan.")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2())
                    .width(Length::Fill),
            ]
            .spacing(12),
        ));

        col = col.push(card_section(
            "TARIF & PERHITUNGAN",
            column![
                row![tariff_field, preset_field].spacing(12),
                row![baseline_field, tdp_field].spacing(12),
                tdp_auto_box,
                text(tdp_hint).size(10).font(theme::mono()).color(theme::muted2()),
                crate::ui::dashed_custom::<Message>(theme::dim(), 1.0, 1.0, 2.0)
                    .width(Length::Fill)
                    .height(1),
                text("Baseline (W) — daya komponen yang tidak diukur sensor: motherboard, RAM, SSD/HDD, fan, dan kerugian PSU. Selalu ditambahkan ke total (total = CPU + GPU + baseline). Default 50 W. Kalibrasi dengan watt meter stopkontak saat idle: baseline = watt dinding − CPU − GPU.")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2())
                    .width(Length::Fill),
                text(if cfg!(windows) {
                    "TDP CPU (W) — batas daya CPU. Hanya dipakai saat LHM mati untuk estimasi: CPU ≈ beban CPU × TDP. Saat LHM live, watt CPU diambil dari sensor CPU Package Power dan TDP diabaikan."
                } else {
                    "TDP CPU (W) — batas daya CPU. Hanya dipakai saat sensor CPU tidak terbaca untuk estimasi: CPU ≈ beban CPU × TDP. Saat sensor live (RAPL/hwmon), watt CPU diambil dari sensor dan TDP diabaikan."
                })
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2())
                    .width(Length::Fill),
            ]
            .spacing(12),
        ));

        let manual_mode = self.form.source == SourceMode::Manual;
        let source_field = field(
            "Mode",
            pick_list(
                vec![SourceMode::Auto, SourceMode::Manual],
                Some(self.form.source),
                Message::SourceSelected,
            )
            .font(theme::mono())
            .text_size(13)
            .padding(8)
            .width(Length::Fill)
            .style(theme::pick)
            .menu_style(theme::pick_menu),
        );
        let manual_field = field(
            "Watt manual",
            text_input("200", &self.form.manual)
                .font(theme::mono())
                .size(13)
                .padding(8)
                .style(move |th, st| theme::input(th, st, self.form.invalid == Some(Field::Manual)))
                .on_input_maybe(
                    manual_mode.then_some(|v: String| Message::Field(Field::Manual, v)),
                ),
        );
        let autostart = checkbox(self.autostart)
            .label(if cfg!(windows) {
                "Jalankan otomatis saat Windows nyala (mulai tersembunyi di tray)"
            } else {
                "Jalankan otomatis saat login (mulai tersembunyi di tray)"
            })
            .on_toggle(Message::ToggleAutostart)
            .size(16)
            .text_size(12)
            .font(theme::mono())
            .style(theme::checkbox_style)
            .width(Length::Fill);
        let actions = row![
            autostart,
            button(text("RESET HISTORY").size(10).font(theme::mono()))
                .padding([7, 12])
                .style(theme::btn_danger)
                .on_press(Message::AskReset),
            button(text("SIMPAN").size(10).font(theme::mono()))
                .padding([7, 14])
                .style(theme::btn_primary)
                .on_press(Message::Save),
        ]
        .spacing(10)
        .align_y(Vertical::Center)
        .width(Length::Fill);
        let mut source_col = column![
            row![source_field, manual_field].spacing(12),
            text("Watt manual aktif hanya pada mode Manual (watt tetap).")
                .size(10)
                .font(theme::mono())
                .color(theme::muted2()),
            crate::ui::dashed::<Message>(theme::dim(), 1.0)
                .width(Length::Fill)
                .height(1),
            actions,
        ]
        .spacing(12);
        if !self.form.msg.is_empty() {
            source_col = source_col.push(
                text(self.form.msg.clone())
                    .size(12)
                    .font(theme::mono())
                    .color(if self.form.msg_ok {
                        theme::blue()
                    } else {
                        theme::red()
                    }),
            );
        }
        col = col.push(card_section("SUMBER DAYA", source_col));

        let (status_text, status_color) = match &self.update {
            UpdateState::Checking => ("Memeriksa update…".to_string(), theme::muted()),
            UpdateState::UpToDate(v) => (format!("Sudah versi terbaru (v{v})."), theme::blue()),
            UpdateState::Available { release } => (
                format!("Versi baru tersedia: v{}.", release.version),
                theme::red(),
            ),
            UpdateState::Downloading(v) => (format!("Mengunduh versi v{v}…"), theme::blue()),
            UpdateState::Failed(e) => (e.clone(), theme::red()),
        };
        let mut update_row = row![
            text("Versi terpasang")
                .size(11)
                .font(theme::mono())
                .color(theme::muted()),
            text(format!("v{VERSION}"))
                .size(12)
                .font(theme::mono())
                .color(theme::ink()),
            Space::new().width(Length::Fill),
            button(text("APA YANG BARU").size(10).font(theme::mono()))
                .padding([6, 10])
                .style(theme::btn_ghost)
                .on_press(Message::OpenChangelog),
            button(text("CEK UPDATE").size(10).font(theme::mono()))
                .padding([6, 12])
                .style(theme::btn_ghost)
                .on_press_maybe(
                    (!matches!(
                        self.update,
                        UpdateState::Checking | UpdateState::Downloading(_)
                    ))
                    .then_some(Message::CheckUpdate)
                ),
        ]
        .spacing(10)
        .align_y(Vertical::Center);
        if let UpdateState::Available { release } = &self.update {
            if release.asset_url.is_some() {
                update_row = update_row.push(
                    button(text("PASANG UPDATE").size(10).font(theme::mono()))
                        .padding([6, 10])
                        .style(theme::btn_red)
                        .on_press(Message::InstallUpdate),
                );
            }
            update_row = update_row.push(
                button(text("HALAMAN RILIS").size(10).font(theme::mono()))
                    .padding([6, 10])
                    .style(theme::btn_ghost)
                    .on_press(Message::OpenUrl(release.page_url.clone())),
            );
        }
        col = col.push(card_section(
            "VERSI & UPDATE",
            column![
                update_row,
                text(status_text)
                    .size(12)
                    .font(theme::mono())
                    .color(status_color),
                text("Cek update memakai GitHub Releases API.")
                    .size(10)
                    .font(theme::mono())
                    .color(theme::muted2()),
            ]
            .spacing(10),
        ));

        scrollable(container(col).padding([14, 22]))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn pad(top: f32, right: f32, bottom: f32, left: f32) -> iced::Padding {
    iced::Padding::default()
        .top(top)
        .right(right)
        .bottom(bottom)
        .left(left)
}

fn map_config_error(err: &str) -> (Option<Field>, String) {
    let key = err
        .strip_prefix("Nilai ")
        .and_then(|s| s.strip_suffix(" tidak valid."));
    match key {
        Some("tariff") => (Some(Field::Tariff), "Nilai Tarif tidak valid.".to_string()),
        Some("baselineW") => (
            Some(Field::Baseline),
            "Nilai Baseline tidak valid.".to_string(),
        ),
        Some("tdpW") => (Some(Field::Tdp), "Nilai TDP tidak valid.".to_string()),
        Some("manualW") => (
            Some(Field::Manual),
            "Nilai Watt manual tidak valid.".to_string(),
        ),
        Some("source") => (Some(Field::Source), "Nilai Sumber tidak valid.".to_string()),
        _ => (None, err.to_string()),
    }
}

fn field<'a>(
    label: &'static str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![
        text(label)
            .size(10)
            .font(theme::mono())
            .color(theme::muted()),
        control.into(),
    ]
    .spacing(5)
    .width(Length::Fill)
    .into()
}

fn card_section<'a>(
    title: &'static str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![
            text(title)
                .size(18)
                .font(theme::display())
                .color(theme::blue()),
            crate::ui::dashed::<Message>(theme::ink(), 2.0)
                .width(Length::Fill)
                .height(2),
            content.into(),
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::panel)
    .into()
}
