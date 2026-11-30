use rune::Key;
use std::time::{Duration, Instant};

// mods
use crate::audio::{DEFAULT_MUTED, DEFAULT_SFX_VOLUME, DEFAULT_VOLUME};
use crate::theme::{Theme, dark_theme};
use crate::views::OrbState;

// constants
// pub const DEFAULT_WORK_DURATION: u64 = 25 * 60; // 25 min; in seconds
pub const DEFAULT_WORK_DURATION: u64 = 10; // 25 min; in seconds
pub const DEFAULT_BREAK_DURATION: u64 = 5 * 60; // 5 min; in seconds
pub const DEFAULT_LONG_BREAK_DURATION: u64 = 15 * 60; // 15 min; in seconds

pub struct State {
    // current block timing
    pub duration_seconds: u64, // total duration of the current block
    pub accumulated_elapsed: Duration, // accumulated time
    pub started_at: Option<Instant>, // when the timer was last started/resumed
    pub last_displayed_second: u64,

    // block and cycle state
    pub is_break: bool,
    pub block_number: u8,

    // duration settings
    pub work_duration: u64,
    pub break_duration: u64,
    pub long_break_duration: u64,

    // session state
    pub session_ended: bool,

    // session statistics
    pub total_focus: Duration,
    pub total_break: Duration,
    pub total_focus_overtime: Duration,
    pub total_break_overtime: Duration,

    // keyboard
    pub pressed_key: Option<Key>,

    // orb
    pub orb_state: OrbState,

    // audio
    pub is_muted: bool,
    pub volume: f32,
    pub sfx_volume: f32,

    // theme
    pub theme: Theme,
}

pub fn initial_state() -> State {
    return State {
        duration_seconds: DEFAULT_WORK_DURATION, // for now only uses default; will add custom options later
        accumulated_elapsed: Duration::from_secs(0),
        started_at: None,
        last_displayed_second: 0,
        is_break: false,
        block_number: 1,
        work_duration: DEFAULT_WORK_DURATION,
        break_duration: DEFAULT_BREAK_DURATION,
        long_break_duration: DEFAULT_LONG_BREAK_DURATION,
        session_ended: false,
        total_focus: Duration::from_secs(0),
        total_break: Duration::from_secs(0),
        total_focus_overtime: Duration::from_secs(0),
        total_break_overtime: Duration::from_secs(0),
        pressed_key: None,
        orb_state: OrbState::new(),
        is_muted: DEFAULT_MUTED,
        volume: DEFAULT_VOLUME,
        sfx_volume: DEFAULT_SFX_VOLUME,
        theme: dark_theme(),
    };
}
