use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    Widgets,
    Clock,
    Focus,
}

impl ViewMode {
    pub fn next(self) -> Self {
        match self {
            ViewMode::Widgets => ViewMode::Clock,
            ViewMode::Clock => ViewMode::Focus,
            ViewMode::Focus => ViewMode::Widgets,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            ViewMode::Widgets => ViewMode::Focus,
            ViewMode::Clock => ViewMode::Widgets,
            ViewMode::Focus => ViewMode::Clock,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeftWidget {
    AnalogClock,
    DigitalClock,
    WorldClock,
}

impl LeftWidget {
    pub const COUNT: usize = 3;

    pub fn index(self) -> usize {
        match self {
            LeftWidget::AnalogClock => 0,
            LeftWidget::DigitalClock => 1,
            LeftWidget::WorldClock => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i % Self::COUNT {
            0 => LeftWidget::AnalogClock,
            1 => LeftWidget::DigitalClock,
            _ => LeftWidget::WorldClock,
        }
    }

    pub fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub fn prev(self) -> Self {
        Self::from_index((self.index() + Self::COUNT - 1) % Self::COUNT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RightWidget {
    FocusTimer,
    Stopwatch,
    Calendar,
}

impl RightWidget {
    pub const COUNT: usize = 3;

    pub fn index(self) -> usize {
        match self {
            RightWidget::FocusTimer => 0,
            RightWidget::Stopwatch => 1,
            RightWidget::Calendar => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i % Self::COUNT {
            0 => RightWidget::FocusTimer,
            1 => RightWidget::Stopwatch,
            _ => RightWidget::Calendar,
        }
    }

    pub fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub fn prev(self) -> Self {
        Self::from_index((self.index() + Self::COUNT - 1) % Self::COUNT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClockFace {
    Digital,
    Float,
    Analog,
    Solar,
    World,
}

impl ClockFace {
    pub const COUNT: usize = 5;

    pub fn index(self) -> usize {
        match self {
            ClockFace::Digital => 0,
            ClockFace::Float => 1,
            ClockFace::Analog => 2,
            ClockFace::Solar => 3,
            ClockFace::World => 4,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i % Self::COUNT {
            0 => ClockFace::Digital,
            1 => ClockFace::Float,
            2 => ClockFace::Analog,
            3 => ClockFace::Solar,
            _ => ClockFace::World,
        }
    }

    pub fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub fn prev(self) -> Self {
        Self::from_index((self.index() + Self::COUNT - 1) % Self::COUNT)
    }

    pub fn name(self) -> &'static str {
        match self {
            ClockFace::Digital => "DIGITAL",
            ClockFace::Float => "FLOAT",
            ClockFace::Analog => "ANALOG",
            ClockFace::Solar => "SOLAR",
            ClockFace::World => "WORLD",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusSubmode {
    Timer,
    Stopwatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentTheme {
    Amber,
    White,
    Orange,
    IceBlue,
    Mint,
    Lavender,
}

impl AccentTheme {
    pub fn next(self) -> Self {
        match self {
            AccentTheme::Amber => AccentTheme::White,
            AccentTheme::White => AccentTheme::Orange,
            AccentTheme::Orange => AccentTheme::IceBlue,
            AccentTheme::IceBlue => AccentTheme::Mint,
            AccentTheme::Mint => AccentTheme::Lavender,
            AccentTheme::Lavender => AccentTheme::Amber,
        }
    }

    pub fn rgb(self) -> (f64, f64, f64) {
        match self {
            AccentTheme::Amber => (1.0, 0.624, 0.039),     // Apple System Yellow/Amber #FF9F0A
            AccentTheme::White => (0.961, 0.961, 0.969),   // Apple Off-White #F5F5F7
            AccentTheme::Orange => (1.0, 0.420, 0.0),      // Apple StandBy Orange #FF6B00
            AccentTheme::IceBlue => (0.392, 0.824, 1.0),   // Apple Ice Blue #64D2FF
            AccentTheme::Mint => (0.188, 0.820, 0.345),    // Apple Green/Mint #30D158
            AccentTheme::Lavender => (0.749, 0.353, 0.949), // Apple Purple #BF5AF2
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SizePreset {
    Compact,
    Standard,
    Large,
}

impl SizePreset {
    pub fn dimensions(self) -> (f64, f64) {
        match self {
            SizePreset::Compact => (360.0, 174.0),
            SizePreset::Standard => (444.0, 212.0),
            SizePreset::Large => (536.0, 254.0),
        }
    }

    pub fn next(self) -> Self {
        match self {
            SizePreset::Compact => SizePreset::Standard,
            SizePreset::Standard => SizePreset::Large,
            SizePreset::Large => SizePreset::Compact,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlarmTone {
    Radial,
    Radar,
    Reflection,
    Alarm,
    Beacon,
}

impl Default for AlarmTone {
    fn default() -> Self {
        AlarmTone::Radial
    }
}

impl AlarmTone {
    pub fn label(self) -> &'static str {
        match self {
            AlarmTone::Radial => "Radial (iOS StandBy)",
            AlarmTone::Radar => "Radar (Classic iPhone)",
            AlarmTone::Reflection => "Reflection",
            AlarmTone::Alarm => "Alarm",
            AlarmTone::Beacon => "Beacon",
        }
    }

    pub fn candidate_paths(self) -> Vec<&'static str> {
        let primary: &[&'static str] = match self {
            AlarmTone::Radial => &[
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Radial-EncoreInfinitum.m4r",
            ],
            AlarmTone::Radar => &[
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Radar.m4r",
            ],
            AlarmTone::Reflection => &[
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Reflection-EncoreInfinitum.m4r",
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Reflection.m4r",
            ],
            AlarmTone::Alarm => &[
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Alarm.m4r",
            ],
            AlarmTone::Beacon => &[
                "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Beacon.m4r",
            ],
        };
        let fallbacks = [
            "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Radial-EncoreInfinitum.m4r",
            "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Radar.m4r",
            "/System/Library/PrivateFrameworks/ToneLibrary.framework/Versions/A/Resources/Ringtones/Alarm.m4r",
        ];
        let mut paths = Vec::with_capacity(primary.len() + fallbacks.len());
        for &p in primary {
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        for &p in &fallbacks {
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
        paths
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub view_mode: ViewMode,
    pub left_widget: LeftWidget,
    pub right_widget: RightWidget,
    pub clock_face: ClockFace,
    pub focus_submode: FocusSubmode,
    pub night_mode: bool,
    pub accent: AccentTheme,
    pub use_24h: bool,
    pub opacity: f64,
    pub size_preset: SizePreset,
    pub sound_enabled: bool,
    #[serde(default)]
    pub alarm_tone: AlarmTone,
    pub timer_duration_secs: u64,
    pub focused_today_secs: u64,
    pub focused_date: String,
    pub window_x: Option<f64>,
    pub window_y: Option<f64>,
}

impl Default for Config {
    fn default() -> Self {
        let today = Local::now().format("%Y-%m-%d").to_string();
        Self {
            view_mode: ViewMode::Widgets,
            left_widget: LeftWidget::AnalogClock,
            right_widget: RightWidget::FocusTimer,
            clock_face: ClockFace::Float,
            focus_submode: FocusSubmode::Timer,
            night_mode: false,
            accent: AccentTheme::Amber,
            use_24h: true,
            opacity: 0.84,
            size_preset: SizePreset::Standard,
            sound_enabled: true,
            alarm_tone: AlarmTone::default(),
            timer_duration_secs: 25 * 60,
            focused_today_secs: 0,
            focused_date: today,
            window_x: None,
            window_y: None,
        }
    }
}

impl Config {
    fn path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        let mut p = PathBuf::from(home);
        p.push("Library");
        p.push("Application Support");
        p.push("StandByTimer");
        p.push("config.json");
        Some(p)
    }

    pub fn load() -> Self {
        let Some(p) = Self::path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(&p) else {
            return Self::default();
        };
        let mut cfg: Config = serde_json::from_str(&raw).unwrap_or_default();
        cfg.opacity = cfg.opacity.clamp(0.50, 0.96);
        if cfg.timer_duration_secs < 60 {
            cfg.timer_duration_secs = 25 * 60;
        }
        let today = Local::now().format("%Y-%m-%d").to_string();
        if cfg.focused_date != today {
            cfg.focused_date = today;
            cfg.focused_today_secs = 0;
        }
        cfg
    }

    pub fn save(&self) {
        if cfg!(test) {
            return;
        }
        let Some(p) = Self::path() else {
            return;
        };
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(p, json);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SetView(ViewMode),
    SetLeftWidget(usize),
    SetRightWidget(usize),
    CycleClockFace,
    SetClockFace(usize),
    ToggleNightMode,
    CycleAccent,
    CycleOpacity,
    Toggle24h,
    CycleSize,
    ToggleSound,
    SetAlarmTone(AlarmTone),
    HideWindow,
    SetFocusSubmode(FocusSubmode),
    TimerToggle,
    TimerReset,
    TimerAdjust(i64),
    TimerPreset(u64),
    StopwatchToggle,
    StopwatchReset,
    JumpToFocus,
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HitTarget {
    pub rect: Rect,
    pub action: Action,
}

pub struct AppState {
    pub config: Config,

    // Countdown timer state (monotonic)
    pub timer_running: bool,
    pub timer_total_ms: u64,
    pub timer_remaining_ms: u64,
    pub timer_finished: bool,
    pub finish_pulse_phase: f64,

    // Stopwatch state (monotonic)
    pub stopwatch_running: bool,
    pub stopwatch_elapsed_ms: u64,

    // Focus accumulator fractional milliseconds
    focus_frac_ms: u64,
    last_tick: Instant,
    last_save: Instant,

    // Hover & interaction state
    pub is_hovered: bool,
    pub hover_alpha: f64,
    pub cursor_x: f64,
    pub cursor_y: f64,
    pub hit_targets: Vec<HitTarget>,
    pub pending_show: bool,
    pub pending_resize: bool,
    pub pending_hide: bool,
}

impl AppState {
    pub fn new() -> Self {
        let config = Config::load();
        let total_ms = config.timer_duration_secs * 1000;
        let now = Instant::now();
        Self {
            config,
            timer_running: false,
            timer_total_ms: total_ms,
            timer_remaining_ms: total_ms,
            timer_finished: false,
            finish_pulse_phase: 0.0,
            stopwatch_running: false,
            stopwatch_elapsed_ms: 0,
            focus_frac_ms: 0,
            last_tick: now,
            last_save: now,
            is_hovered: false,
            hover_alpha: 0.0,
            cursor_x: -1.0,
            cursor_y: -1.0,
            hit_targets: Vec::with_capacity(32),
            pending_show: false,
            pending_resize: false,
            pending_hide: false,
        }
    }

    pub fn tick(&mut self) {
        self.tick_at(Instant::now());
    }

    fn tick_at(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(self.last_tick);
        let dt_ms = elapsed.as_millis() as u64;
        // Advance last_tick only by the whole milliseconds consumed so sub-millisecond
        // remainders carry over to the next tick instead of drifting slow.
        self.last_tick += Duration::from_millis(dt_ms);

        // Clamp dt_ms to avoid huge jumps after sleep (still handle reasonable elapsed)
        let dt_clamped = dt_ms.min(5_000);
        let dt_sec = (dt_clamped as f64) / 1000.0;

        // Smooth hover fade
        let target_alpha = if self.is_hovered { 1.0 } else { 0.0 };
        let speed = if self.is_hovered { 9.0 } else { 5.5 };
        self.hover_alpha += (target_alpha - self.hover_alpha) * (dt_sec * speed).min(1.0);
        if (self.hover_alpha - target_alpha).abs() < 0.005 {
            self.hover_alpha = target_alpha;
        }

        // Midnight rollover check for today's focused total
        let today = Local::now().format("%Y-%m-%d").to_string();
        if self.config.focused_date != today {
            self.config.focused_date = today;
            self.config.focused_today_secs = 0;
        }

        let mut actively_focusing = false;

        if self.timer_running {
            actively_focusing = true;
            if dt_ms >= self.timer_remaining_ms {
                self.timer_remaining_ms = 0;
                self.timer_running = false;
                self.timer_finished = true;
                self.finish_pulse_phase = 0.0;
                self.pending_show = true;
                self.config.save();
                // Surface the timer view so the Stop button is immediately visible
                match self.config.view_mode {
                    ViewMode::Clock => {
                        self.config.view_mode = ViewMode::Focus;
                        self.config.focus_submode = FocusSubmode::Timer;
                    }
                    ViewMode::Widgets if self.config.right_widget != RightWidget::FocusTimer => {
                        self.config.right_widget = RightWidget::FocusTimer;
                    }
                    ViewMode::Focus if self.config.focus_submode != FocusSubmode::Timer => {
                        self.config.focus_submode = FocusSubmode::Timer;
                    }
                    _ => {}
                }
            } else {
                self.timer_remaining_ms -= dt_ms;
            }
        }

        if self.stopwatch_running {
            actively_focusing = true;
            self.stopwatch_elapsed_ms = self.stopwatch_elapsed_ms.saturating_add(dt_ms);
        }

        if actively_focusing {
            self.focus_frac_ms += dt_ms;
            if self.focus_frac_ms >= 1000 {
                let whole_secs = self.focus_frac_ms / 1000;
                self.focus_frac_ms %= 1000;
                self.config.focused_today_secs += whole_secs;
            }
            if now.duration_since(self.last_save).as_secs() >= 15 {
                self.config.save();
                self.last_save = now;
            }
        }

        if self.timer_finished {
            self.finish_pulse_phase = (self.finish_pulse_phase + dt_sec * 3.2) % (std::f64::consts::TAU);
        }
    }

    pub fn apply_action(&mut self, action: Action) {
        let mut should_save = true;
        match action {
            Action::SetView(v) => self.config.view_mode = v,
            Action::SetLeftWidget(i) => self.config.left_widget = LeftWidget::from_index(i),
            Action::SetRightWidget(i) => self.config.right_widget = RightWidget::from_index(i),
            Action::CycleClockFace => self.config.clock_face = self.config.clock_face.next(),
            Action::SetClockFace(i) => self.config.clock_face = ClockFace::from_index(i),
            Action::ToggleNightMode => self.config.night_mode = !self.config.night_mode,
            Action::CycleAccent => {
                if self.config.night_mode {
                    self.config.night_mode = false;
                } else {
                    self.config.accent = self.config.accent.next();
                }
            }
            Action::CycleOpacity => {
                // Cycle between translucent glass (0.70), balanced obsidian (0.84), deep OLED black (0.94)
                self.config.opacity = if self.config.opacity < 0.77 {
                    0.84
                } else if self.config.opacity < 0.90 {
                    0.94
                } else {
                    0.70
                };
            }
            Action::Toggle24h => self.config.use_24h = !self.config.use_24h,
            Action::CycleSize => {
                self.config.size_preset = self.config.size_preset.next();
                self.pending_resize = true;
            }
            Action::ToggleSound => self.config.sound_enabled = !self.config.sound_enabled,
            Action::SetAlarmTone(tone) => self.config.alarm_tone = tone,
            Action::HideWindow => {
                self.pending_hide = true;
                should_save = false;
            }
            Action::SetFocusSubmode(m) => self.config.focus_submode = m,
            Action::TimerToggle => {
                if self.timer_finished {
                    // Stop the ringing alarm and reset ready for next run
                    self.timer_finished = false;
                    self.timer_running = false;
                    self.timer_remaining_ms = self.timer_total_ms;
                } else if self.timer_remaining_ms == 0 {
                    self.timer_remaining_ms = self.timer_total_ms;
                    self.timer_running = true;
                } else {
                    self.timer_running = !self.timer_running;
                }
                should_save = false;
            }
            Action::TimerReset => {
                self.timer_running = false;
                self.timer_finished = false;
                self.timer_remaining_ms = self.timer_total_ms;
                should_save = false;
            }
            Action::TimerAdjust(delta_secs) => {
                let current_secs = (self.timer_total_ms / 1000) as i64;
                let next_secs = (current_secs + delta_secs).clamp(60, 180 * 60) as u64;
                self.config.timer_duration_secs = next_secs;
                self.timer_total_ms = next_secs * 1000;
                if !self.timer_running {
                    self.timer_remaining_ms = self.timer_total_ms;
                    self.timer_finished = false;
                } else {
                    let rem = (self.timer_remaining_ms as i64 + delta_secs * 1000)
                        .clamp(1000, self.timer_total_ms as i64)
                        as u64;
                    self.timer_remaining_ms = rem;
                }
            }
            Action::TimerPreset(mins) => {
                let secs = mins * 60;
                self.config.timer_duration_secs = secs;
                self.timer_total_ms = secs * 1000;
                self.timer_remaining_ms = self.timer_total_ms;
                self.timer_running = false;
                self.timer_finished = false;
            }
            Action::StopwatchToggle => {
                self.stopwatch_running = !self.stopwatch_running;
                should_save = false;
            }
            Action::StopwatchReset => {
                self.stopwatch_running = false;
                self.stopwatch_elapsed_ms = 0;
                should_save = false;
            }
            Action::JumpToFocus => {
                self.config.view_mode = ViewMode::Focus;
                if self.stopwatch_running && !self.timer_running {
                    self.config.focus_submode = FocusSubmode::Stopwatch;
                } else {
                    self.config.focus_submode = FocusSubmode::Timer;
                }
            }
        }
        if should_save {
            self.config.save();
        }
    }

    pub fn timer_progress(&self) -> f64 {
        if self.timer_total_ms == 0 {
            return 0.0;
        }
        (self.timer_remaining_ms as f64 / self.timer_total_ms as f64).clamp(0.0, 1.0)
    }

    pub fn format_timer(&self) -> String {
        let total_secs = (self.timer_remaining_ms + 999) / 1000;
        let h = total_secs / 3600;
        let m = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        if h > 0 {
            format!("{:02}:{:02}:{:02}", h, m, s)
        } else {
            format!("{:02}:{:02}", m, s)
        }
    }

    pub fn format_stopwatch(&self) -> String {
        let total_secs = self.stopwatch_elapsed_ms / 1000;
        let h = total_secs / 3600;
        let m = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        if h > 0 {
            format!("{:02}:{:02}:{:02}", h, m, s)
        } else {
            let tenths = (self.stopwatch_elapsed_ms % 1000) / 100;
            format!("{:02}:{:02}.{}", m, s, tenths)
        }
    }

    pub fn format_focused_today(&self) -> String {
        let secs = self.config.focused_today_secs;
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        if h > 0 {
            format!("{}H {:02}M", h, m)
        } else if m > 0 {
            format!("{}M", m)
        } else if secs > 0 {
            format!("{}S", secs)
        } else {
            "0M".to_string()
        }
    }

    pub fn is_alarm_ringing(&self) -> bool {
        self.timer_finished && self.config.sound_enabled
    }

    pub fn has_live_activity(&self) -> bool {
        self.timer_running || self.stopwatch_running || self.timer_finished
    }

    pub fn live_activity_text(&self) -> String {
        if self.timer_running || self.timer_finished {
            if self.timer_finished {
                "00:00".to_string()
            } else {
                self.format_timer()
            }
        } else {
            let total_secs = self.stopwatch_elapsed_ms / 1000;
            let m = total_secs / 60;
            let s = total_secs % 60;
            format!("{:02}:{:02}", m, s)
        }
    }

    pub fn live_activity_progress(&self) -> f64 {
        if self.timer_running || self.timer_finished {
            self.timer_progress()
        } else {
            ((self.stopwatch_elapsed_ms % 60_000) as f64) / 60_000.0
        }
    }

    pub fn hit_test(&self, x: f64, y: f64) -> Option<Action> {
        // Iterate in reverse so top-most controls win
        for t in self.hit_targets.iter().rev() {
            if t.rect.contains(x, y) {
                return Some(t.action);
            }
        }
        None
    }

    pub fn now_parts(&self) -> TimeParts {
        let now = Local::now();
        let hour24 = now.hour();
        let (display_hour, ampm) = if self.config.use_24h {
            (hour24, None)
        } else {
            let is_pm = hour24 >= 12;
            let h12 = match hour24 % 12 {
                0 => 12,
                h => h,
            };
            (h12, Some(if is_pm { "PM" } else { "AM" }))
        };

        let hour_str = if self.config.use_24h {
            format!("{:02}", display_hour)
        } else {
            format!("{}", display_hour)
        };

        TimeParts {
            hour24,
            minute: now.minute(),
            second: now.second(),
            millis: now.timestamp_subsec_millis(),
            hour_str,
            minute_str: format!("{:02}", now.minute()),
            second_str: format!("{:02}", now.second()),
            ampm,
            weekday_upper: now.format("%A").to_string().to_uppercase(),
            weekday_short: now.format("%a").to_string().to_uppercase(),
            month_upper: now.format("%B").to_string().to_uppercase(),
            month_short: now.format("%b").to_string().to_uppercase(),
            day: now.day(),
            year: now.year(),
            month: now.month(),
            tz_offset: now.format("UTC%:z").to_string(),
            utc_offset_hours: now.offset().local_minus_utc() as f64 / 3600.0,
            iso_week: now.iso_week().week(),
            ordinal: now.ordinal(),
        }
    }
}

#[allow(dead_code)]
pub struct TimeParts {
    pub hour24: u32,
    pub minute: u32,
    pub second: u32,
    pub millis: u32,
    pub hour_str: String,
    pub minute_str: String,
    pub second_str: String,
    pub ampm: Option<&'static str>,
    pub weekday_upper: String,
    pub weekday_short: String,
    pub month_upper: String,
    pub month_short: String,
    pub day: u32,
    pub year: i32,
    pub month: u32,
    pub tz_offset: String,
    pub utc_offset_hours: f64,
    pub iso_week: u32,
    pub ordinal: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_preserves_submillisecond_remainders_without_drift() {
        let start = Instant::now();
        let mut state = AppState {
            config: Config::default(),
            timer_running: true,
            timer_total_ms: 25 * 60 * 1000,
            timer_remaining_ms: 25 * 60 * 1000,
            timer_finished: false,
            finish_pulse_phase: 0.0,
            stopwatch_running: true,
            stopwatch_elapsed_ms: 0,
            focus_frac_ms: 0,
            last_tick: start,
            last_save: start,
            is_hovered: false,
            hover_alpha: 0.0,
            cursor_x: -1.0,
            cursor_y: -1.0,
            hit_targets: Vec::new(),
            pending_show: false,
            pending_resize: false,
            pending_hide: false,
        };

        // Simulate 30,000 ticks at 50.5 ms each (1,515,000 ms = 25m 15s total).
        // With the old as_millis() truncation, 30,000 * 0.5 ms = 15 seconds would be lost.
        let step = Duration::from_micros(50_500);
        let mut now = start;
        let ticks_for_25m = (25 * 60 * 1_000_000u64) / 50_500; // 29,702 ticks = 1,499,951.0 ms
        for _ in 0..ticks_for_25m {
            now += step;
            state.tick_at(now);
        }

        let expected_ms = (ticks_for_25m * 50_500) / 1_000;
        assert_eq!(state.stopwatch_elapsed_ms, expected_ms);
        assert_eq!(state.timer_remaining_ms, 25 * 60 * 1000 - expected_ms);
        assert!(!state.timer_finished);

        // One more 50.5 ms tick pushes elapsed past 25:00.000
        now += step;
        state.tick_at(now);
        assert!(state.timer_finished);
        assert!(state.is_alarm_ringing());
        assert!(state.pending_show);
        assert_eq!(state.timer_remaining_ms, 0);
        assert_eq!(state.stopwatch_elapsed_ms, ((ticks_for_25m + 1) * 50_500) / 1_000);

        // Clicking Stop / TimerToggle stops the alarm and resets without restarting
        state.apply_action(Action::TimerToggle);
        assert!(!state.timer_finished);
        assert!(!state.is_alarm_ringing());
        assert!(!state.timer_running);
        assert_eq!(state.timer_remaining_ms, 25 * 60 * 1000);
    }

    #[test]
    fn alarm_tones_have_labels_and_candidate_paths() {
        let all = [
            AlarmTone::Radial,
            AlarmTone::Radar,
            AlarmTone::Reflection,
            AlarmTone::Alarm,
            AlarmTone::Beacon,
        ];
        for tone in all {
            assert!(!tone.label().is_empty());
            assert!(!tone.candidate_paths().is_empty());
        }
    }
}
