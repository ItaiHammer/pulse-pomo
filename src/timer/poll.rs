use rune::Tx;
use std::time::{Duration, Instant};

// mods
use super::timing::{get_elapsed, is_running};
use crate::audio::{BLOCK_COMPLETE_SFX, play_sfx};
use crate::state::State;

pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let running: bool = is_running(s);

    // continue polling until the timer is not running and the pause animation finishes
    if running || s.orb_state.pause_progress < 1.0 {
        let now: Instant = Instant::now();

        // calculate time since the last animation update
        if let Some(last_update) = s.orb_state.last_update {
            let delta_time: f32 = now.duration_since(last_update).as_secs_f32();

            s.orb_state.update(delta_time, running);
        }

        s.orb_state.last_update = Some(now);

        tx.wake_after(Duration::from_millis(16));
    } else {
        // prevent animation jumps when resuming
        s.orb_state.last_update = None;
    }

    let elapsed: u64 = get_elapsed(s).as_secs();
    let changed: bool = elapsed != s.last_displayed_second;

    // audio check for block complete
    if s.last_displayed_second < s.duration_seconds && elapsed >= s.duration_seconds {
        play_sfx(s, BLOCK_COMPLETE_SFX);
    }

    s.last_displayed_second = elapsed;

    // rune doesn't animate polling updates by default
    // enable animations when the time changes
    if changed {
        tx.animated();
    }

    return changed;
}
